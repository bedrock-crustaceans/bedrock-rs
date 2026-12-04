//! What the biome tests share: loading one document, contexts, packs, the fixture files.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::fmt::Write as _;
use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_biome_server::{Beta, Biome};
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::errors;

/// A behaviour-pack context of a pack other than a base-game pack: the engine version, no
/// toggles, no world version.
pub fn context() -> LoadContext {
    LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 30)),
        false,
    )
}

/// The context of a base-game pack.
pub fn base_game() -> LoadContext {
    let mut cx = context();
    cx.is_base_game_pack = true;
    cx
}

/// The context with the Beta APIs toggle on.
pub fn beta_apis() -> LoadContext {
    let options = LoadOptions {
        beta_apis: true,
        ..LoadOptions::default()
    };
    LoadContext::for_pack(
        &options,
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 30)),
        false,
    )
}

/// The context with the Molang compile check on.
#[cfg(feature = "molang")]
pub fn checked(mut cx: LoadContext) -> LoadContext {
    cx.molang = Some(std::sync::Arc::new(
        bedrock_addon_core::molang::MolangCheck::new(),
    ));
    cx
}

/// The path every single-file test loads from.
pub fn path() -> PackPath {
    PackPath::from_static("biomes/demo.biome.json")
}

/// Loads `text` as a biome.
pub fn load(text: &str, cx: &LoadContext) -> Result<Document<Biome>, Rejected> {
    Biome::parse(&path(), text.as_bytes(), cx)
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads(text: &str, cx: &LoadContext) -> Document<Biome> {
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

/// Loads `text` as a beta biome.
pub fn load_beta(text: &str, cx: &LoadContext) -> Result<Document<Beta>, Rejected> {
    Beta::parse(&path(), text.as_bytes(), cx)
}

/// A document of `version` with `payload` as `minecraft:biome`.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:biome": {payload}}}"#)
}

/// A payload named `identifier` with `components` (a JSON object's members).
pub fn payload(identifier: &str, components: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}"#
    )
}

/// A document of `version` named `identifier` with `components`.
pub fn biome(version: &str, identifier: &str, components: &str) -> String {
    document(version, &payload(identifier, components))
}

/// The findings whose code matches `code`.
pub fn with<'a>(
    diagnostics: &'a Diagnostics,
    code: impl Fn(&Code) -> bool + 'a,
) -> Vec<&'a Diagnostic> {
    diagnostics.iter().filter(move |d| code(&d.code)).collect()
}

/// Whether a finding has `code`, `severity` and exactly the text `text`.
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

/// The texts of the findings at `severity`, for assertion messages.
pub fn texts(diagnostics: &Diagnostics, severity: Severity) -> Vec<String> {
    diagnostics
        .iter()
        .filter(|d| d.severity == severity)
        .map(|d| format!("{} {}", d.location.json_path, d.code))
        .collect()
}

/// The fixture `<rest>` of the family's `tests/fixtures`, found the same from every package
/// that includes this file.
pub fn fixture_dir(rest: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/biome_server").join(rest)
}

/// A fixture file's text.
pub fn fixture(rest: &str) -> String {
    let path = fixture_dir(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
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

/// The vanilla `plains.biome.json` of format 1.21.110: the BDS 1.26.36.1
/// `behavior_packs/vanilla/biomes/plains.biome.json`.
pub fn vanilla_plains() -> String {
    fixture("vanilla/plains_1_21_110.biome.json")
}

/// The engine's own biome input `name` (its unit tests' documents, of 1.26.60).
pub fn engine(name: &str) -> String {
    fixture(&format!("engine/{name}"))
}

/// The engine's inputs that load as a stable biome, with the version each is written in.
pub const ENGINE_STABLE: [(&str, (u16, u16, u16)); 10] = [
    ("test_biome_2_1_21_120.json", (1, 21, 120)),
    ("test_biome_1_1_21_120.json", (1, 21, 120)),
    ("ocean_1_21_120.json", (1, 21, 120)),
    ("bamboo_jungle_1_21_120.json", (1, 21, 120)),
    ("desert_tags_1_26_0.json", (1, 26, 0)),
    ("tags_1_21_120.json", (1, 21, 120)),
    ("desert_village_type_1_26_0.json", (1, 26, 0)),
    ("empty_1_21_120.json", (1, 21, 120)),
    ("hell_1_21_120.json", (1, 21, 120)),
    ("desert_tags_1_21_110.json", (1, 21, 110)),
];

/// The engine's two `"beta"` inputs (the first with the four experimental attributes).
pub const ENGINE_BETA: [&str; 2] = ["beta_environment_attributes.json", "beta_empty.json"];

/// The engine's format-string template (`{}` = the identifier) filled with `test:biome`: an
/// overworld surface builder at 1.21.120.
pub fn engine_template() -> String {
    engine("overworld_builder_1_21_120.fmt.txt")
        .replacen("{}", "test:biome", 1)
        .replace("{{", "{")
        .replace("}}", "}")
}

/// A beta biome from a base-game pack with one environment attribute.
pub fn beta_with_an_attribute() -> String {
    document(
        "beta",
        r#"{"description": {"identifier": "test:beta"}, "components": {}, "environment_attributes": {"minecraft:experimental_float_attr_1": {"operation": "add", "value": 1.0}}}"#,
    )
}

/// An empty beta biome.
pub fn empty_beta() -> String {
    document(
        "beta",
        r#"{"description": {"identifier": "test:b"}, "components": {}}"#,
    )
}

/// A biome replacing `crimson_forest` in `dimension`, with `builder` as its surface builder
/// (none when empty).
pub fn replacing(version: &str, dimension: &str, builder: &str) -> String {
    let mut components = format!(
        r#""minecraft:replace_biomes": {{"replacements": [{{"dimension": "{dimension}", "targets": ["crimson_forest"], "amount": 0.5, "noise_frequency_scale": 1.0}}]}}"#
    );
    if !builder.is_empty() {
        write!(
            components,
            r#", "minecraft:surface_builder": {{"builder": {builder}}}"#
        )
        .expect("a string takes the text");
    }
    biome(version, "test:replacer", &components)
}

/// A mesa builder's members.
pub const MESA: &str = r#"{"type": "minecraft:mesa", "sea_floor_depth": 7, "sea_floor_material": "minecraft:gravel", "foundation_material": "minecraft:stone", "mid_material": "minecraft:hardened_clay", "top_material": "minecraft:red_sand", "sea_material": "minecraft:water", "clay_material": "minecraft:white_terracotta", "hard_clay_material": "minecraft:hardened_clay", "bryce_pillars": false, "has_forest": false}"#;

/// A capped builder's members.
pub const CAPPED: &str = r#"{"type": "minecraft:capped", "floor_materials": ["minecraft:netherrack"], "ceiling_materials": ["minecraft:netherrack"], "sea_material": "minecraft:lava", "foundation_material": "minecraft:netherrack"}"#;

/// A noise-gradient builder's members.
pub const NOISE_GRADIENT: &str = r#"{"type": "minecraft:noise_gradient", "noise_descriptor": {"name": "test:gradient", "first_octave": -5, "amplitudes": [1.0, 0.0, 1.0]}, "non_replaceable_blocks": ["minecraft:bedrock"], "noise_block_specifiers": [{"range": {"min": -0.4, "max": -0.1}, "block": "minecraft:stone"}, {"range": {"min": 0.0, "max": 0.4}, "block": "minecraft:tuff"}]}"#;

/// A biome of `version` whose surface and subsurface builders are both [`NOISE_GRADIENT`].
pub fn noise_gradient_builders(version: &str) -> String {
    let components = format!(
        r#""minecraft:surface_builder": {{"builder": {NOISE_GRADIENT}}}, "minecraft:subsurface_builder": {{"builder": {NOISE_GRADIENT}}}"#
    );
    biome(version, "test:gradient", &components)
}

/// A 1.26.30 biome whose surface builder is a noise gradient with `specifiers`.
pub fn gradient(specifiers: &str) -> String {
    let components = format!(
        r#""minecraft:surface_builder": {{"builder": {{"type": "minecraft:noise_gradient", "noise_descriptor": {{"name": "test:gradient", "first_octave": -5, "amplitudes": [1.0]}}, "noise_block_specifiers": [{specifiers}]}}}}"#
    );
    biome("1.26.30", "test:gradient", &components)
}

/// The one finding of a refused document at warning or above: its code (by `matches`),
/// severity and path.
#[track_caller]
pub fn only(found: &Diagnostics, code: impl Fn(&Code) -> bool, at: &str) {
    let all: Vec<_> = found
        .iter()
        .filter(|d| d.severity >= Severity::Warning)
        .collect();
    assert_eq!(all.len(), 1, "{found:#?}");
    assert!(code(&all[0].code), "{found:#?}");
    assert_eq!(all[0].severity, Severity::Error, "{found:#?}");
    assert_eq!(all[0].location.json_path.to_string(), at, "{found:#?}");
}

/// The paths of the errors whose code is `id`.
pub fn error_paths(diagnostics: &Diagnostics, id: &str) -> Vec<String> {
    diagnostics
        .iter()
        .filter(|d| d.code.id() == id && d.severity == Severity::Error)
        .map(|d| d.location.json_path.to_string())
        .collect()
}
