//! The engine version as the ceiling of an item: a document above it, and a member the engine
//! the pack runs on does not read yet.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_item::component::{Cooldown, CooldownType};

use crate::item::common::*;

/// A 1.26.0 cooldown of type `attack`, a member read from engine 1.21.130 on.
fn cooldown_of_type_attack() -> String {
    item(
        "1.26.0",
        "demo:x",
        r#""minecraft:cooldown": {"category": "x", "duration": 1.0, "type": "attack"}"#,
    )
}

/// A third-party pack's context on engine 1.21.120.
fn engine_1_21_120() -> LoadContext {
    let mut old = third_party();
    old.engine_version = FormatVersion::new(1, 21, 120);
    old
}

#[test]
fn a_member_the_engine_reads_is_read() {
    let normal = loads(&cooldown_of_type_attack(), &third_party());
    assert_eq!(
        normal.components.get::<Cooldown>().unwrap().kind,
        CooldownType::Attack
    );
}

/// On an older engine the member is read as absent (the type's default) and kept for
/// write-back.
#[test]
fn a_member_above_the_engine_version_is_read_as_absent_and_kept() {
    let lowered = loads(&cooldown_of_type_attack(), &engine_1_21_120());
    let cooldown = lowered.components.get::<Cooldown>().unwrap();
    assert_eq!(cooldown.kind, CooldownType::Use);
    let at = bedrock_addon_json::JsonPath::of_keys([
        "minecraft:item",
        "components",
        "minecraft:cooldown",
    ]);
    assert!(lowered.unknown().get(&at, "type").is_some());
}

/// The engine reads every member the crate predicts for an older engine, so no line of the
/// game stands behind `FieldSinceEngine`: an information.
#[test]
fn a_member_above_the_engine_version_is_told_once_as_an_information() {
    let lowered = loads(&cooldown_of_type_attack(), &engine_1_21_120());
    let told: Vec<_> = lowered
        .diagnostics()
        .iter()
        .filter(|f| matches!(f.code.id(), "core/field_since_engine"))
        .collect();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].severity, Severity::Info, "{told:#?}");
}

/// A JSON item above `CurrentGameSemVersion` (1.26.60) is refused by `validateParsedVersion`
/// with its version text, at `format_version`.
#[test]
fn a_json_item_above_the_engine_is_refused_with_the_json_path_s_text() {
    let text = item("1.26.61", "demo:x", r#""minecraft:icon": "x""#);
    let refused = rejects(&text, &third_party());
    assert_eq!(
        error_texts(&refused),
        ["document's version is out of handled range"]
    );
    assert_eq!(error_paths(&refused), ["format_version"]);
}

/// An MCB item above the engine is refused by slice selection, with its own text.
#[test]
fn an_mcb_item_above_the_engine_is_refused_with_the_slice_selection_s_text() {
    let text = item("1.26.61", "demo:x", r#""minecraft:icon": "x""#);
    let mut mcb = third_party();
    mcb.source = bedrock_addon_core::load::DocumentSource::Mcb;
    assert_eq!(
        error_texts(&rejects(&text, &mcb)),
        ["unsupported version: no parser available for version 1.26.61"]
    );
}
