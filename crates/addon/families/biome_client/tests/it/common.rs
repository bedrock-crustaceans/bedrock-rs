//! What the client-biome tests share: loading one document, contexts, the findings it gives and
//! fixture files.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::path::PathBuf;
use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_core::document::{ComponentRef, Content, Document, Rejected};
use bedrock_addon_core::load::{BiomeRenderIdentifiers, LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_core::version::{BaseGameVersion, MinEngineVersion, SemVersion};
use bedrock_addon_family_biome_client::component::BiomeMusic;
use bedrock_addon_family_biome_client::{Beta, BiomeClient};
use indexmap::IndexMap;
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{errors, json};

/// The file every single-file test loads from.
pub const PATH: &str = "biomes/demo.client_biome.json";

/// A `minecraft:water_appearance` member, so that a document has a component of its own.
pub const WATER: &str = r##""minecraft:water_appearance": {"surface_color": "#617B64"}"##;

/// The four render identifier components, in the order vanilla inserts them.
pub const RENDER_IDS: [&str; 4] = [
    "minecraft:atmosphere_identifier",
    "minecraft:color_grading_identifier",
    "minecraft:lighting_identifier",
    "minecraft:water_identifier",
];

/// A beta document with one float environment attribute.
pub const BETA: &str = r##"{"description": {"identifier": "myns:glade"},
    "components": {"minecraft:sky_color": {"sky_color": "#102030"}},
    "environment_attributes": {"minecraft:experimental_float_attr_1": {"operation": "add", "value": 1.0}}}"##;

/// The engine's stable inputs that the game loads.
pub const ENGINE_LOADED: [&str; 10] = [
    "mesa_1_21_40.json",
    "water_opacity_1_21_90.json",
    "cubemap_1_21_130.json",
    "water_color_and_opacity_1_21_90.json",
    "water_color_and_opacity_1_21_70.json",
    "bare_identifier_1_21_70.json",
    "water_color_1_21_90.json",
    "many_components_with_render_identifiers_1_21_130.json",
    "swamp_grass_map_1_21_40.json",
    "many_components_with_precipitation_1_21_130.json",
];

/// The engine's two `"beta"` inputs.
pub const ENGINE_BETA: [&str; 2] = [
    "beta_with_environment_attributes.json",
    "beta_without_environment_attributes.json",
];

/// A resource-pack context of a pack other than a base-game pack: the engine version, no
/// toggles, no world version (every world-gated entry applies).
pub fn context() -> LoadContext {
    LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        Some(MinEngineVersion::new(1, 26, 30)),
        false,
    )
}

/// The context in a world of base-game version `major.minor.patch`.
pub fn world(major: u16, minor: u16, patch: u16) -> LoadContext {
    let mut cx = context();
    cx.world_base_game_version = BaseGameVersion::new(SemVersion::new(major, minor, patch));
    cx
}

/// The context of a base-game pack.
pub fn base_game() -> LoadContext {
    let mut cx = context();
    cx.is_base_game_pack = true;
    cx
}

/// The context with the Beta APIs toggle on.
pub fn beta_apis() -> LoadContext {
    let mut cx = context();
    cx.beta_apis = true;
    cx
}

/// A context whose renderer knows the render identifiers of `myns:glade`.
pub fn glade_render_identifiers() -> LoadContext {
    let mut cx = context();
    let mut map = IndexMap::new();
    map.insert(
        bedrock_addon_core::id::Id::parse("myns:glade"),
        BiomeRenderIdentifiers {
            atmosphere: bedrock_addon_core::id::Id::parse("myns:a"),
            color_grading: bedrock_addon_core::id::Id::parse("myns:c"),
            lighting: bedrock_addon_core::id::Id::parse("myns:l"),
            water: bedrock_addon_core::id::Id::parse("myns:w"),
        },
    );
    cx.client_render_identifiers = Some(Arc::new(map));
    cx
}

/// The path every single-file test loads from.
pub fn path() -> PackPath {
    PackPath::from_static(PATH)
}

/// Loads `text` as a client biome.
pub fn load(text: &str, cx: &LoadContext) -> Result<Document<BiomeClient>, Rejected> {
    BiomeClient::parse(&path(), text.as_bytes(), cx)
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads(text: &str, cx: &LoadContext) -> Document<BiomeClient> {
    match load(text, cx) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Loads `text` and requires it to be rejected.
#[track_caller]
pub fn rejected(text: &str, cx: &LoadContext) -> Diagnostics {
    match load(text, cx) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// Loads `text` as a beta client biome.
pub fn load_beta(text: &str, cx: &LoadContext) -> Result<Document<Beta>, Rejected> {
    Beta::parse(&path(), text.as_bytes(), cx)
}

/// A document of `version` with `payload` as `minecraft:client_biome`.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:client_biome": {payload}}}"#)
}

/// A document of `version` named `identifier` with `components` (a JSON object's members).
pub fn biome(version: &str, identifier: &str, components: &str) -> String {
    document(
        version,
        &format!(
            r#"{{"description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}"#
        ),
    )
}

/// A beta document of `myns:glade` with `attributes` (a JSON object's members) as its
/// `environment_attributes`.
pub fn beta_with_attributes(attributes: &str) -> String {
    document(
        "beta",
        &format!(
            r#"{{"description": {{"identifier": "myns:glade"}}, "components": {{}}, "environment_attributes": {{{attributes}}}}}"#
        ),
    )
}

/// A document holding every component of the newest format.
pub fn every_component() -> String {
    biome(
        "1.21.130",
        "myns:glade",
        r##""minecraft:ambient_sounds": {"addition": {"asset": "a", "chance": 0.25}, "loop": "l", "mood": "m",
              "underwater_addition": {"asset": "ua", "chance": 1}, "underwater_loop": "ul", "underwater_mood": "um"},
           "minecraft:biome_music": {"volume_multiplier": 0.5, "music_definition": "glade", "underwater_music": false},
           "minecraft:fog_appearance": {"fog_identifier": "myns:fog"},
           "minecraft:foliage_appearance": {"color": {"color_map": "dry_foliage"}},
           "minecraft:grass_appearance": {"color": [1, 2, 3], "grass_is_shaded": false},
           "minecraft:dry_foliage_color": {"color": "#A0B0C0"},
           "minecraft:sky_color": {"sky_color": "#102030"},
           "minecraft:water_appearance": {"surface_color": "#44AFF5", "surface_opacity": 0.65},
           "minecraft:atmosphere_identifier": {"atmosphere_identifier": "myns:a"},
           "minecraft:color_grading_identifier": {"color_grading_identifier": "myns:c"},
           "minecraft:lighting_identifier": {"lighting_identifier": "myns:l"},
           "minecraft:water_identifier": {"water_identifier": "myns:w"},
           "minecraft:cubemap_identifier": {"cubemap_identifier": "myns:sky"},
           "minecraft:precipitation": {"ash": 0.05}"##,
    )
}

/// The document of `version` that each struct of the chain is parsed from as written: a
/// swampland with a water colour and a looping sound.
pub fn as_written_document(version: &str) -> String {
    biome(
        version,
        "minecraft:swampland",
        r##""minecraft:water_appearance": {"surface_color": "#617B64"},
           "minecraft:ambient_sounds": {"loop": "l"}"##,
    )
}

/// A legacy document stamped 1.21.45 with a bare identifier.
pub const LEGACY_1_21_45: &str = r#"{"format_version": "1.21.45", "minecraft:client_biome": {"description": {"identifier": "plains"}, "components": {}}}"#;

/// The two documents whose grass appearance the chain gives in the 1.21.100 shape: one the
/// step from 1.21.40 inserted (swampland's table), one the step from 1.21.90 converted (any
/// biome but `roofed_forest`).
pub fn upgraded_grass() -> [Document<BiomeClient>; 2] {
    let inserted = loads(&biome("1.21.40", "minecraft:swampland", WATER), &context());
    let converted = loads(
        &biome(
            "1.21.90",
            "myns:glade",
            r##""minecraft:grass_appearance": {"color": "#507a32"}"##,
        ),
        &context(),
    );
    [inserted, converted]
}

/// A 1.21.100 document whose music the step from 1.21.100 converts for a biome that is no
/// water biome.
pub fn upgraded_music() -> String {
    biome(
        "1.21.100",
        "minecraft:warped_forest",
        r#""minecraft:biome_music": {"volume_multiplier": 0.5, "music_definition": "m"}"#,
    )
}

/// A 1.21.110 document whose `addition` is written empty.
pub fn empty_addition() -> String {
    biome(
        "1.21.110",
        "myns:glade",
        r#""minecraft:ambient_sounds": {"addition": "", "loop": "l"}"#,
    )
}

/// The document written back, as JSON.
pub fn written(document: &Document<BiomeClient>) -> bedrock_addon_json::Value {
    json(&document.to_json().expect("the document writes"))
}

/// The `minecraft:client_biome` payload of a JSON document.
pub fn payload(document: &bedrock_addon_json::Value) -> Option<&bedrock_addon_json::Value> {
    document.as_object()?.get("minecraft:client_biome")
}

/// The `components` object a document writes back.
pub fn components(document: &Document<BiomeClient>) -> bedrock_addon_json::Value {
    written(document)
        .as_object()
        .and_then(|root| root.get("minecraft:client_biome"))
        .and_then(|payload| payload.as_object())
        .and_then(|payload| payload.get("components"))
        .cloned()
        .expect("components")
}

/// The component `name` a document writes back.
pub fn component(
    document: &Document<BiomeClient>,
    name: &str,
) -> Option<bedrock_addon_json::Value> {
    components(document)
        .as_object()
        .and_then(|components| components.get(name))
        .cloned()
}

/// The component names a document writes back, in order.
pub fn names(document: &Document<BiomeClient>) -> Vec<String> {
    components(document)
        .as_object()
        .unwrap()
        .keys()
        .map(|key| key.as_str().to_owned())
        .collect()
}

/// The names of the components a step inserted.
pub fn synthesized(document: &Document<BiomeClient>) -> Vec<&str> {
    document
        .components
        .iter()
        .filter_map(|entry| match entry {
            ComponentRef::Typed {
                name,
                synthesized: true,
                ..
            } => Some(name),
            _ => None,
        })
        .collect()
}

/// The `music_definition` a 1.21.70 document of `identifier` has once upgraded in `cx`.
pub fn music(identifier: &str, cx: &LoadContext) -> Option<String> {
    let loaded = loads(&biome("1.21.70", identifier, ""), cx);
    loaded
        .components
        .get::<BiomeMusic>()
        .and_then(|music| music.music_definition.clone())
        .map(|definition| definition.as_str().to_owned())
}

/// How many findings have a code `code` accepts.
pub fn count(diagnostics: &Diagnostics, code: impl Fn(&Code) -> bool) -> usize {
    diagnostics.iter().filter(|d| code(&d.code)).count()
}

/// Whether a finding has `severity`, exactly the text `text` and a code `code` accepts.
pub fn has(
    diagnostics: &Diagnostics,
    code: impl Fn(&Code) -> bool,
    severity: Severity,
    text: &str,
) -> bool {
    diagnostics
        .iter()
        .any(|d| code(&d.code) && d.severity == severity && d.code.to_string() == text)
}

/// Whether a finding at `at` has `severity` and a code `code` accepts.
pub fn has_at(
    diagnostics: &Diagnostics,
    code: impl Fn(&Code) -> bool,
    severity: Severity,
    at: &str,
) -> bool {
    diagnostics.iter().any(|d| {
        code(&d.code) && d.severity == severity && format!("/{}", d.location.json_path) == at
    })
}

/// Requires exactly one finding with a code `code` accepts, an error at `at` (a JSON path
/// without its leading `/`).
#[track_caller]
pub fn one_error(found: &Diagnostics, code: impl Fn(&Code) -> bool, at: &str) {
    let hits: Vec<_> = found.iter().filter(|d| code(&d.code)).collect();
    assert_eq!(hits.len(), 1, "{at}: {:?}", texts(found));
    assert_eq!(hits[0].severity, Severity::Error, "{at}");
    assert_eq!(hits[0].location.json_path.to_string(), at);
}

/// Requires the first error of a refused document to have a code `code` accepts, at `at`; every
/// other error is one of the loader's closing lines ("Invalid Client Biome file", "Failed to
/// load client biome document: {}").
#[track_caller]
pub fn first_error(found: &Diagnostics, code: impl Fn(&Code) -> bool, at: &str) {
    let errors: Vec<_> = found
        .iter()
        .filter(|d| d.severity >= Severity::Warning)
        .collect();
    assert!(!errors.is_empty(), "{found:#?}");
    assert!(code(&errors[0].code), "{found:#?}");
    assert_eq!(errors[0].severity, Severity::Error, "{found:#?}");
    assert_eq!(errors[0].location.json_path.to_string(), at, "{found:#?}");
    assert!(
        errors[1..].iter().all(|d| {
            matches!(
                d.code.id(),
                "biome_client/invalid_file" | "biome_client/failed_to_load"
            ) && d.severity == Severity::Error
        }),
        "{found:#?}"
    );
}

/// The finding of a version no parser covers.
pub fn no_parser(code: &Code) -> bool {
    matches!(code.id(), "core/no_parser_for_version")
}

/// The findings as text, for assertion messages.
pub fn texts(diagnostics: &Diagnostics) -> Vec<String> {
    diagnostics
        .iter()
        .map(|d| format!("{:?} {} {}", d.severity, d.location.json_path, d.code))
        .collect()
}

/// The fixture path `tests/fixtures/<rest>` of this family.
pub fn fixture_dir(rest: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(rest)
}

/// A fixture file's text.
pub fn fixture(rest: &str) -> String {
    let path = fixture_dir(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// One of the game's own client-biome inputs of 1.26.60, under `tests/fixtures/engine/`.
pub fn engine(name: &str) -> String {
    fixture(&format!("engine/{name}"))
}

/// Every file of a fixture directory, sorted by name: `(file name, text)`.
pub fn fixtures(rest: &str) -> Vec<(String, String)> {
    let mut files: Vec<_> = std::fs::read_dir(fixture_dir(rest))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect()
}
