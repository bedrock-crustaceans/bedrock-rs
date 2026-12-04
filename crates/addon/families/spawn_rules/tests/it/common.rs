//! What the spawn tests share: contexts with and without the Simplified Spawn Rules experiment,
//! loading one document, and finding diagnostics by code, severity and text.

use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{Experiment, Experiments, LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_spawn_rules::{
    Condition, MobSpawnRules, SimplifiedSpawnRules, SpawnRules, StandardSpawnRules,
};
use uuid::Uuid;

/// A behaviour-pack context at engine 1.26.20, no experiments.
pub fn context() -> LoadContext {
    with_options(&LoadOptions::default())
}

/// A behaviour-pack context of a world with `options`.
pub fn with_options(options: &LoadOptions) -> LoadContext {
    let mut cx = LoadContext::for_pack(
        options,
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 20)),
        false,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    cx
}

/// The options of a world with the Simplified Spawn Rules experiment on.
pub fn simplified_options() -> LoadOptions {
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::SimplifiedSpawnRules);
    LoadOptions {
        experiments,
        ..LoadOptions::default()
    }
}

/// The context with the Simplified Spawn Rules experiment on.
pub fn experiment() -> LoadContext {
    with_options(&simplified_options())
}

/// Loads `text` as `spawn_rules/x.json`.
pub fn load(text: &str, cx: &LoadContext) -> Result<Document<SpawnRules>, Rejected> {
    SpawnRules::parse(
        &PackPath::from_static("spawn_rules/x.json"),
        text.as_bytes(),
        cx,
    )
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads(text: &str, cx: &LoadContext) -> Document<SpawnRules> {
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

/// The standard rules of a document.
#[track_caller]
pub fn standard(document: &Document<SpawnRules>) -> &StandardSpawnRules {
    match document.value() {
        SpawnRules::Standard(rules) => rules,
        SpawnRules::Simplified(rules) => panic!("simplified: {rules:#?}"),
    }
}

/// The simplified rules of a document.
#[track_caller]
pub fn simplified(document: &Document<SpawnRules>) -> &SimplifiedSpawnRules {
    match document.value() {
        SpawnRules::Simplified(rules) => rules,
        SpawnRules::Standard(rules) => panic!("standard: {rules:#?}"),
    }
}

/// A 1.8.0 document for `x:mob` in the animal pool with `conditions` (the array's elements).
pub fn legacy(conditions: &str) -> String {
    format!(
        r#"{{"format_version": "1.8.0", "minecraft:spawn_rules": {{"description": {{"identifier": "x:mob", "population_control": "animal"}}, "conditions": [{conditions}]}}}}"#
    )
}

/// A document of `version` with `payload` as `minecraft:spawn_rules`.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:spawn_rules": {payload}}}"#)
}

/// Loads one legacy condition with body `body` (the members of the condition object): the
/// condition, what vanilla makes of it, and the document's findings.
#[track_caller]
pub fn condition(body: &str) -> (Condition, MobSpawnRules, Diagnostics) {
    let document = loads(&legacy(&format!("{{{body}}}")), &context());
    let rules = standard(&document);
    let condition = rules.conditions.as_ref().expect("conditions")[0].clone();
    let mob = condition.to_spawn_rules();
    (condition, mob, document.diagnostics().clone())
}

/// The findings whose code matches `code`.
pub fn with<'a>(
    diagnostics: &'a Diagnostics,
    code: impl Fn(&Code) -> bool + 'a,
) -> Vec<&'a Diagnostic> {
    diagnostics.iter().filter(|d| code(&d.code)).collect()
}

/// Whether a finding has `code`, `severity` and exactly `text` as its message.
pub fn has_text(
    diagnostics: &Diagnostics,
    code: impl Fn(&Code) -> bool,
    severity: Severity,
    text: &str,
) -> bool {
    diagnostics
        .iter()
        .any(|d| code(&d.code) && d.severity == severity && d.code.to_string() == text)
}

/// The code names of the findings at or above `severity`.
pub fn names(diagnostics: &Diagnostics, severity: Severity) -> Vec<&'static str> {
    diagnostics
        .at_least(severity)
        .map(|d| d.code.id())
        .collect()
}

/// The findings' paths, as text.
pub fn paths(diagnostics: &[&Diagnostic]) -> Vec<String> {
    diagnostics
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect()
}

/// Whether the rejection ends with vanilla's closing line `text`.
pub fn closes_with(diagnostics: &Diagnostics, text: &str) -> bool {
    diagnostics.iter().last().is_some_and(|d| {
        matches!(
            d.code.id(),
            "spawn_rules/failed_rules" | "spawn_groups/failed_groups"
        ) && d.severity == Severity::Error
            && d.code.to_string() == text
    })
}

/// Writes `value` and requires the text to read back strictly to an equal value that writes the
/// same text again.
#[track_caller]
pub fn round_trip<T: Content + PartialEq + std::fmt::Debug>(
    value: &T,
    path: &str,
    cx: &LoadContext,
) -> String {
    let text = value.to_json().expect("written");
    let again = T::parse(&PackPath::new(path).expect("a path"), text.as_bytes(), cx)
        .unwrap_or_else(|r| panic!("re-read: {:#?}\n{text}", r.diagnostics));
    assert_eq!(again.value(), value, "{text}");
    assert_eq!(again.to_json().expect("rewritten"), text);
    text
}

/// A fixture file's text, named by its path below `tests/fixtures`.
pub fn fixture(rest: &str) -> String {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// An engine input by file name.
pub fn engine(name: &str) -> String {
    fixture(&format!("engine/{name}"))
}

/// A `.fmt.txt` template of the engine with its `{}` filled in order.
pub fn render_engine(name: &str, values: &[&str]) -> String {
    let mut text = engine(name);
    for value in values {
        text = text.replacen("{}", value, 1);
    }
    text.replace("{{", "{").replace("}}", "}")
}

/// The engine's standard template filled with one monster and one weighted condition.
pub fn engine_standard_template() -> String {
    render_engine(
        "case-4.fmt.txt",
        &[
            "test:mob",
            "monster",
            r#""minecraft:weight": {"default": 1}"#,
        ],
    )
}

/// The findings at warning level or above: `(code name, severity, path, text)`.
pub fn found(d: &Diagnostics) -> Vec<(String, Severity, String, String)> {
    d.iter()
        .filter(|f| f.severity >= Severity::Warning)
        .map(|f| {
            (
                f.code.id().to_owned(),
                f.severity,
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect()
}

/// The warning `(code, severity, path, text)` of the member `member` of the placement.
pub fn placement_warning(
    code: &str,
    member: &str,
    text: &str,
) -> (String, Severity, String, String) {
    (
        code.to_owned(),
        Severity::Warning,
        format!("minecraft:spawn_rules/placement/{member}"),
        text.to_owned(),
    )
}

/// A document of `version` whose simplified payload is `x:mob` with `body` after the
/// description.
pub fn modern(version: &str, body: &str) -> String {
    document(
        version,
        &format!(r#"{{"description": {{"identifier": "x:mob"}}{body}}}"#),
    )
}

/// The object-form text of `key` for `x:mob`.
pub fn object_form(key: &str) -> String {
    format!(
        "Spawn rules for minecraft:{key} in x:mob need to be put inside a json object - it has to start with an \"{{\" and end with a \"}}\" - using default values"
    )
}

/// The members of [`wrong_shapes`] the reader keeps as written.
pub const WRONG_SHAPE_KEYS: [&str; 4] = [
    "minecraft:height_filter",
    "minecraft:delay_filter",
    "minecraft:herd",
    "minecraft:spawns_on_block_filter",
];

/// A document without a `format_version` whose one condition has members of the wrong shape.
pub fn wrong_shapes() -> String {
    r#"{"minecraft:spawn_rules": {"description": {"identifier": "x:mob", "population_control": "animal"}, "conditions": [{"minecraft:height_filter": 7, "minecraft:delay_filter": "x", "minecraft:herd": 3, "minecraft:spawns_on_block_filter": null}]}}"#.to_owned()
}

/// The five rules of `experimental_y_2026_drop_4/spawn_rules/` (1.26.60, format 1.8.0).
pub const DROP_4: [&str; 5] = ["frostbite", "skeleton", "spider", "stray", "zombie"];

/// The members after the description of a simplified document with a placement of registered
/// names and one condition (the engine's `ExistantPlacements_Parse_NoWarnings`).
pub const REGISTERED: &str = r#", "placement": {"type": "minecraft:on_ground", "heightmap": "minecraft:world_surface", "spawn_predicate": "minecraft:light_monster", "spawn_obstruction_predicate": "minecraft:unobstructed"}, "conditions": [{"weight": 99}]"#;
