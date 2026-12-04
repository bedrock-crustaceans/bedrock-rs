//! What the spawn-group tests share: the load context, loading one group, finding diagnostics
//! by code, severity and text, and the fixture files.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Kind, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_spawn_groups::{MobSpawnRules, SpawnGroup};
use uuid::Uuid;

/// A behaviour-pack context at engine 1.26.20, no experiments.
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

/// Loads `text` as the spawn group `definitions/spawn_groups/x.json`.
pub fn load_group(text: &str) -> Result<Document<SpawnGroup>, Rejected> {
    SpawnGroup::parse(
        &PackPath::from_static("definitions/spawn_groups/x.json"),
        text.as_bytes(),
        &context(),
    )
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
        d.code.id() == "spawn_groups/failed_groups"
            && d.severity == Severity::Error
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

/// A fixture file's text, below `tests/fixtures/`.
pub fn fixture(rest: &str) -> String {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Vanilla's unit-test template with one condition `{ body }`.
pub fn template(body: &str) -> String {
    format!(
        r#"{{ "format_version": "1.8.0", "minecraft:spawn_groups": {{ "description": {{ "identifier": "test:test_mob", "population_control": "monster" }}, "conditions": [ {{ {body} }} ] }} }}"#
    )
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads(text: &str) -> Document<SpawnGroup> {
    load_group(text).unwrap_or_else(|r| panic!("rejected: {:#?}", r.diagnostics))
}

/// Loads `text` and requires it to be rejected.
#[track_caller]
pub fn rejected(text: &str) -> Diagnostics {
    match load_group(text) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The group's one condition: its spawn weight, what the runtime keeps, the findings.
#[track_caller]
pub fn one(body: &str) -> (i32, MobSpawnRules, Diagnostics) {
    let document = loads(&template(body));
    let condition = &document.conditions.as_ref().unwrap()[0];
    let rules = document.spawn_rules().remove(0);
    (
        condition.spawn_weight(),
        rules,
        document.diagnostics().clone(),
    )
}

/// Findings of a value of the wrong type.
pub fn invalid_type(code: &Code) -> bool {
    code.kind() == Kind::WrongType
}

/// Findings of a value outside what the game accepts.
pub fn invalid_value(code: &Code) -> bool {
    code.kind() == Kind::InvalidValue
}

/// Findings of a member the game requires.
pub fn missing_field(code: &Code) -> bool {
    code.kind() == Kind::MissingRequired
}
