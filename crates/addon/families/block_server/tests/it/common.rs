//! What the block tests share: contexts, loading one document and the fixture files.

#![allow(dead_code, reason = "each test module uses part of the helpers")]
use bedrock_addon_json::Object;
use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_block_server::Block;
use uuid::Uuid;

use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::id::BlockId;
use bedrock_addon_family_block_server::component::CollisionBoundingBox;
use bedrock_addon_family_block_server::component::CollisionBox;
use bedrock_addon_family_block_server::component::vec3;
use bedrock_addon_family_block_server::component::{DestructibleByMining, LightEmission};
use bedrock_addon_family_block_server::{Permutation, StateValues};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::errors;

/// Whether `code` asks for a toggle the pack does not have (`upcoming_creator_features`,
/// the beta APIs): the toggle rules a block document meets, its own and the core's. Not the
/// beta-features gate, which shares the kind.
pub fn missing_toggles(code: &Code) -> bool {
    matches!(
        code.id(),
        "core/missing_toggles"
            | "core/missing_toggles_worded"
            | "core/toggle_use_format_version"
            | "core/turn_on_toggle"
            | "core/turn_on_toggle_before"
            | "block_server/custom_properties_version"
            | "block_server/custom_permutations_version"
            | "block_server/multi_block_horizontal_toggle"
            | "block_server/member_needs_creator_features"
            | "block_server/needs_creator_features"
    )
}

/// One of the ten packs allowed the legacy creator features.
pub const ALLOW_LISTED: Uuid = Uuid::from_u128(0xda09_e399_6f5e_4287_a013_4cf1_3de3_2166);

/// A behaviour-pack context: the engine version, no toggles.
pub fn context() -> LoadContext {
    let mut cx = LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 20)),
        false,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    cx
}

/// The context with Upcoming Creator Features on.
pub fn ucf() -> LoadContext {
    let options = LoadOptions {
        upcoming_creator_features: true,
        ..LoadOptions::default()
    };
    let mut cx = LoadContext::for_pack(
        &options,
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 20)),
        false,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    cx
}

/// The context with the Voxel Shapes experiment on.
pub fn voxel_shapes() -> LoadContext {
    let mut cx = context();
    cx.experiments
        .insert(bedrock_addon_core::load::Experiment::VoxelShapes);
    cx
}

/// The context of an allow-listed pack (legacy creator features).
pub fn allow_listed() -> LoadContext {
    let mut cx = context();
    cx.pack_uuid = ALLOW_LISTED;
    cx
}

/// A context whose pack's `min_engine_version` is `version`.
pub fn pack_version(major: u16, minor: u16, patch: u16) -> LoadContext {
    let mut cx = context();
    cx.min_engine_version = Some(MinEngineVersion::new(major, minor, patch));
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    cx
}

/// Loads `text` as `blocks/demo/x.json`.
pub fn load(text: &str, cx: &LoadContext) -> Result<Document<Block>, Rejected> {
    Block::parse(
        &PackPath::from_static("blocks/demo/x.json"),
        text.as_bytes(),
        cx,
    )
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads(text: &str, cx: &LoadContext) -> Document<Block> {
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

/// A document of `version` with `payload` as `minecraft:block`.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:block": {payload}}}"#)
}

/// The findings whose code matches `code`.
pub fn with<'a>(
    diagnostics: &'a Diagnostics,
    code: impl Fn(&Code) -> bool + 'a,
) -> impl Iterator<Item = &'a Diagnostic> + 'a {
    diagnostics.iter().filter(move |d| code(&d.code))
}

/// Whether a finding has `code`, `severity` and a text containing `text`.
pub fn has(
    diagnostics: &Diagnostics,
    code: impl Fn(&Code) -> bool,
    severity: Severity,
    text: &str,
) -> bool {
    diagnostics
        .iter()
        .any(|d| code(&d.code) && d.severity == severity && d.code.to_string().contains(text))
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

/// The block in the shape of the newest format, as `{"minecraft:block": payload}`: the value
/// an upgrade gave, whatever version the writer would write it at.
pub fn newest_shape(
    block: &bedrock_addon_core::document::Document<Block>,
) -> bedrock_addon_json::Value {
    use bedrock_addon_core::versioning::VersionStruct;
    let mut object = Object::new();
    object.insert(
        "minecraft:block",
        block.value().write().expect("the block has a JSON form"),
    );
    // With the document's unknown members, where the document has them.
    let mut value = object.into();
    let _ = bedrock_addon_core::document::merge_unknown(&mut value, block.unknown());
    value
}

/// A 1.26.20 document of `payload`.
pub fn modern(payload: &str) -> String {
    document("1.26.20", payload)
}

/// A 1.26.20 block `demo:x` with `components`.
pub fn modern_components(components: &str) -> String {
    modern(&format!(
        r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}}}"#
    ))
}

/// The findings at warning level or above.
pub fn warnings(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.at_least(Severity::Warning).collect()
}

/// The finding with `code`, `severity` and vanilla's `text` exactly, if any.
pub fn find<'d>(
    d: &'d Diagnostics,
    code: fn(&Code) -> bool,
    severity: Severity,
    text: &str,
) -> Option<&'d Diagnostic> {
    d.iter()
        .find(|f| code(&f.code) && f.severity == severity && f.code.to_string() == text)
}

/// The findings in one line each: severity, path, code and text.
pub fn brief(d: &Diagnostics) -> Vec<String> {
    d.iter()
        .map(|f| {
            format!(
                "{:?} {} {:?} {}",
                f.severity, f.location.json_path, f.code, f.code
            )
        })
        .collect()
}

/// Requires a finding with `code`, `severity` and vanilla's `text`.
#[track_caller]
pub fn expect(d: &Diagnostics, code: fn(&Code) -> bool, severity: Severity, text: &str) {
    assert!(
        find(d, code, severity, text).is_some(),
        "no {severity:?} finding with the text {text:?}: {:#?}",
        brief(d)
    );
}

/// Requires a finding with `code` and `severity` whose path ends with `path`.
#[track_caller]
pub fn expect_at(d: &Diagnostics, code: fn(&Code) -> bool, severity: Severity, path: &str) {
    assert!(
        d.iter().any(|f| code(&f.code)
            && f.severity == severity
            && f.location.json_path.to_string().contains(path)),
        "no {severity:?} finding at …{path}: {:#?}",
        brief(d)
    );
}

/// The findings of a document, loaded or rejected.
pub fn findings(
    text: &str,
    cx: &bedrock_addon_core::load::LoadContext,
) -> (Option<Block>, Diagnostics) {
    match load(text, cx) {
        Ok(document) => {
            let d = document.diagnostics().clone();
            (Some(document.into_value()), d)
        }
        Err(rejected) => (None, rejected.diagnostics),
    }
}

/// A test of a finding's code.
pub type CodeTest = fn(&Code) -> bool;

pub fn invalid_value(c: &Code) -> bool {
    c.kind() == Kind::InvalidValue
}

pub fn toggle_kind(c: &Code) -> bool {
    c.kind() == Kind::Toggle
}

/// `cx` with the Molang compile check (with the `molang` feature).
pub fn molang(cx: bedrock_addon_core::load::LoadContext) -> bedrock_addon_core::load::LoadContext {
    #[cfg(feature = "molang")]
    {
        let mut cx = cx;
        cx.molang = Some(std::sync::Arc::new(
            bedrock_addon_core::molang::MolangCheck::new(),
        ));
        cx
    }
    #[cfg(not(feature = "molang"))]
    cx
}

/// The findings at `path` (below `minecraft:block`) whose code passes `code`.
pub fn found_at<'d>(
    d: &'d Diagnostics,
    code: fn(&Code) -> bool,
    path: &str,
) -> Vec<&'d bedrock_addon_core::diagnostic::Diagnostic> {
    d.iter()
        .filter(|f| {
            code(&f.code) && f.location.json_path.to_string() == format!("minecraft:block/{path}")
        })
        .collect()
}

pub fn unrecognized_field(c: &Code) -> bool {
    matches!(c.id(), "core/unrecognized_field")
}

pub fn unrecognized_component(c: &Code) -> bool {
    matches!(
        c.id(),
        "block_server/child_not_valid"
            | "core/component_not_in_schema"
            | "core/unrecognized_component"
            | "core/unrecognized_component_worded"
            | "loot/unknown_condition"
            | "loot/unsupported_function"
            | "particle/unrecognized_component"
    )
}

pub fn invalid_type(c: &Code) -> bool {
    c.kind() == Kind::WrongType
}

/// A base-game context (the game's test blocks are `minecraft:` blocks).
pub fn base_game() -> LoadContext {
    let mut cx = context();
    cx.is_base_game_pack = true;
    cx
}

/// A test document of `tests/fixtures/engine/`.
pub fn game_test_document(name: &str) -> String {
    fixture(&format!("engine/{name}.json"))
}

/// A fmt template of the game's tests filled as `fmt::format` fills it: `{}` with `version`, each
/// `{:.2f}` with the next of `numbers` at two decimals, `{{` / `}}` as braces.
pub fn render(template: &str, version: &str, numbers: &[f32]) -> String {
    let mut out = template.replace("{{", "\u{1}").replace("}}", "\u{2}");
    out = out.replacen("{}", version, 1);
    for number in numbers {
        out = out.replacen("{:.2f}", &format!("{number:.2}"), 1);
    }
    out.replace('\u{1}', "{").replace('\u{2}', "}")
}

/// The collision box of the base components of a loaded block.
pub fn collision(block: &bedrock_addon_family_block_server::Block) -> CollisionBox {
    block
        .components
        .get::<CollisionBox>()
        .cloned()
        .expect("a collision box")
}

/// A box by its corners.
pub fn min_max(min: [f32; 3], max: [f32; 3]) -> CollisionBoundingBox {
    CollisionBoundingBox {
        min: Some(vec3(min[0], min[1], min[2])),
        max: Some(vec3(max[0], max[1], max[2])),
        ..CollisionBoundingBox::default()
    }
}

/// The texts of the errors of `d`.
pub fn error_texts(d: &Diagnostics) -> Vec<String> {
    d.iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.code.to_string())
        .collect()
}

/// A 1.26.70 block with `components`.
pub fn newest(components: &str) -> String {
    document(
        "1.26.70",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
        ),
    )
}

/// The findings of `d` with `code`, severity error, at `path` below `minecraft:block`.
pub fn errors_at<'d>(
    d: &'d Diagnostics,
    code: fn(&Code) -> bool,
    path: &str,
) -> Vec<&'d bedrock_addon_core::diagnostic::Diagnostic> {
    found_at(d, code, path)
        .into_iter()
        .filter(|f| f.severity == Severity::Error)
        .collect()
}

pub fn deprecated(c: &Code) -> bool {
    c.kind() == Kind::Deprecated
}

/// A 1.26.20 block with `description` members and `components`.
pub fn block(description: &str, components: &str) -> String {
    document(
        "1.26.20",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"{description}}}, "components": {components}}}"#
        ),
    )
}

/// Whether a finding has `code`, `severity`, and a path ending with `path`.
pub fn has_at(d: &Diagnostics, code: fn(&Code) -> bool, severity: Severity, path: &str) -> bool {
    d.iter().any(|f| {
        code(&f.code) && f.severity == severity && f.location.json_path.to_string().ends_with(path)
    })
}

pub fn invalid_enum_value(c: &Code) -> bool {
    // By kind: the variant and the definitions that were it.
    c.kind() == Kind::InvalidEnumValue
}

/// `value` as compact JSON text with every object's members sorted by key.
pub fn sorted(value: &bedrock_addon_json::Value) -> String {
    if let Some(object) = value.as_object() {
        let mut members: Vec<_> = object.iter().collect();
        members.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        let inner: Vec<String> = members
            .into_iter()
            .map(|(k, v)| format!("{:?}:{}", k.as_str(), sorted(v)))
            .collect();
        format!("{{{}}}", inner.join(","))
    } else if let Some(array) = value.as_array() {
        let inner: Vec<String> = array.iter().map(sorted).collect();
        format!("[{}]", inner.join(","))
    } else {
        bedrock_addon_json::compact_text(value).unwrap()
    }
}

/// A base-game behaviour pack for engine 1.26.50 with Upcoming Creator Features on: every
/// component and `internal_vanilla_data` load.
pub fn everything() -> LoadContext {
    let options = LoadOptions {
        upcoming_creator_features: true,
        ..LoadOptions::default()
    };
    let mut cx = LoadContext::for_pack(
        &options,
        uuid::Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 50)),
        true,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    cx
}

/// A 1.26.50 block document with `description` members and `components`.
pub fn vanilla_block(description: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.50", "minecraft:block": {{"description": {{"identifier": "minecraft:x"{description}}}, "components": {{{components}}}}}}}"#
    )
}

/// The documents whose optional members are all left out: `(what, description, components)`.
pub const SPARSE: [(&str, &str, &str); 19] = [
    (
        "redstone_conductivity",
        "",
        r#""minecraft:redstone_conductivity": {}"#,
    ),
    // One member written: the other is still left out.
    (
        "redstone_conductivity with redstone_conductor",
        "",
        r#""minecraft:redstone_conductivity": {"redstone_conductor": true}"#,
    ),
    (
        "redstone_consumer",
        "",
        r#""minecraft:redstone_consumer": {}"#,
    ),
    (
        "redstone_producer",
        "",
        r#""minecraft:redstone_producer": {"power": 5}"#,
    ),
    ("flammable", "", r#""minecraft:flammable": {}"#),
    (
        "random_offset",
        "",
        r#""minecraft:random_offset": {"x": {"range": {"min": 0, "max": 0}}}"#,
    ),
    (
        "tick",
        "",
        r#""minecraft:tick": {"interval_range": [10, 20]}"#,
    ),
    ("entity_fall_on", "", r#""minecraft:entity_fall_on": {}"#),
    ("leashable", "", r#""minecraft:leashable": {}"#),
    (
        "crafting_table",
        "",
        r#""minecraft:crafting_table": {"crafting_tags": ["demo"]}"#,
    ),
    (
        "placement_filter",
        "",
        r#""minecraft:placement_filter": {}"#,
    ),
    (
        "placement_filter condition",
        "",
        r#""minecraft:placement_filter": {"conditions": [{}]}"#,
    ),
    (
        "liquid_detection",
        "",
        r#""minecraft:liquid_detection": {"detection_rules": [{}]}"#,
    ),
    ("block_entity", "", r#""minecraft:block_entity": {}"#),
    ("selection_box", "", r#""minecraft:selection_box": {}"#),
    (
        "multi_block",
        r#", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "up"}}"#,
        r#""minecraft:movable": {"movement_type": "popped"}"#,
    ),
    (
        "internal_vanilla_data",
        r#", "internal_vanilla_data": {}"#,
        "",
    ),
    (
        "placement_direction",
        r#", "traits": {"minecraft:placement_direction": {"enabled_states": ["minecraft:cardinal_direction"]}}"#,
        "",
    ),
    (
        "geometry",
        "",
        r#""minecraft:geometry": {"identifier": "geometry.demo"}, "minecraft:material_instances": {"*": {"texture": "demo"}}"#,
    ),
];

/// A block `demo:x` of `version` whose components are `components` (an object's text).
pub fn with_components(version: &str, components: &str) -> String {
    document(
        version,
        &format!(r#"{{"description": {{"identifier": "demo:x"}}, "components": {components}}}"#),
    )
}

/// A block `demo:x` of 1.26.60 whose block entity has the container `value`.
pub fn container(value: &str) -> String {
    newest(&format!(
        r#""minecraft:block_entity": {{"container": {value}}}"#
    ))
}

/// Components with the members only the base game's blocks may have.
pub const BASE_GAME_MEMBERS: &str = r#"{"minecraft:geometry": "geometry.x", "minecraft:material_instances": {"*": {"texture": "x", "dithering": true}},
        "minecraft:connection_rule": {"vanilla_connections_from": ["fence"]}}"#;

/// In a cereal document of another pack the members only the base game binds are unknown
/// ones, 0x4 under 0xfffc: the block is refused, as for `internal_vanilla_data`.
#[test]
fn base_game_members_are_unknown_elsewhere() {
    let components = BASE_GAME_MEMBERS;
    let unknown = |c: &Code| matches!(c.id(), "core/unrecognized_field");
    let d = rejected(&block("", components), &ucf());
    assert!(
        has_at(&d, unknown, Severity::Error, "*/dithering"),
        "{d:#?}"
    );
    assert!(
        has_at(&d, unknown, Severity::Error, "vanilla_connections_from"),
        "{d:#?}"
    );
}

/// The game's box `(-8, 0, -8) + (25, 8, 25)`, beyond the block.
pub const OVERFLOW: [f32; 6] = [-8.0, 0.0, -8.0, 25.0, 8.0, 25.0];

/// A block `demo:x` of `version` with the traits `traits`.
pub fn with_traits(traits: &str, version: &str) -> String {
    document(
        version,
        &format!(
            r#"{{"description": {{"identifier": "demo:x", "traits": {traits}}}, "components": {{}}}}"#
        ),
    )
}

/// A geometry that rotates by the cardinal direction, and its material instances.
pub const N_WAY_GEOMETRY: &str = r#""minecraft:geometry": {"identifier": "geometry.x", "n_way_visual_rotation": {"y": "minecraft:cardinal_direction"}}, "minecraft:material_instances": {"*": {"texture": "x"}}"#;

/// A lamp built with the constructors: one state of its own and a permutation that lights it.
pub fn ruby_lamp() -> Block {
    let mut ruby = Block::new(BlockId::from_static("demo:ruby_lamp"));
    ruby.description
        .states
        .insert("demo:lit".to_owned(), StateValues::bools());
    ruby.components.insert(DestructibleByMining::seconds(1.5));
    ruby.permutations
        .push(Permutation::when("q.block_state('demo:lit')").with(LightEmission(15)));
    ruby
}

/// A base-game pack for engine 1.26.50, as the game loads its own blocks.
pub fn vanilla_1_26_50() -> bedrock_addon_core::load::LoadContext {
    vanilla_pack(1, 26, 50)
}

/// The base-game pack of the 1.26.70 install: its `min_engine_version` is 1.26.70.
pub fn vanilla_1_26_70() -> bedrock_addon_core::load::LoadContext {
    vanilla_pack(1, 26, 70)
}

/// A base-game behaviour pack whose `min_engine_version` is `major.minor.patch`.
fn vanilla_pack(major: u16, minor: u16, patch: u16) -> bedrock_addon_core::load::LoadContext {
    let mut cx = bedrock_addon_core::load::LoadContext::for_pack(
        &bedrock_addon_core::load::LoadOptions::default(),
        uuid::Uuid::from_u128(7),
        bedrock_addon_core::pack_identity::PackType::Behavior,
        Some(bedrock_addon_core::version::MinEngineVersion::new(
            major, minor, patch,
        )),
        true,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    cx
}
