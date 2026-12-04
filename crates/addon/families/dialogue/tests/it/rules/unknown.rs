//! The members the game never reads: each an `UnrecognizedField` info of ours.

use bedrock_addon_core::diagnostic::{Code, Severity, codes};
use bedrock_addon_json::JsonPath;

use crate::common::*;

/// Vanilla never reads other members; ours reports each as an `UnrecognizedField` info; the
/// same holds for scenes and buttons.
#[test]
fn unknown_members_are_infos() {
    let document = loads(&fixture_text("unknown_members/dialogue/unknown.json"));
    let found: Vec<_> = document
        .diagnostics()
        .iter()
        .map(|d| (d.code.clone(), d.severity, d.location.json_path.to_string()))
        .collect();
    let info = |at: &str| {
        (
            Code::from(&codes::UNRECOGNIZED_FIELD),
            Severity::Info,
            at.to_owned(),
        )
    };
    assert_eq!(
        found,
        [
            info("extra"),
            info("author"),
            info("minecraft:npc_dialogue/notes"),
            info("minecraft:npc_dialogue/scenes/0/buttons/0/icon"),
            info("minecraft:npc_dialogue/scenes/0/custom"),
        ]
    );
}

/// The registry reports the infos too, and `expected.json` lists every finding at every
/// severity (an unlisted info fails the fixture).
#[test]
fn unknown_members_are_infos_of_the_registry() {
    let registry = load_fixture("unknown_members");
    assert_eq!(registry.diagnostics().count(), 5);
    assert!(registry.diagnostics().all(|d| d.severity == Severity::Info));
    let a = scene(&registry, "a");
    assert_eq!(
        a.unknown()
            .members_at(&JsonPath::new())
            .map(|(k, _)| k)
            .collect::<Vec<_>>(),
        ["custom"]
    );
}

#[test]
fn a_skipped_file_reports_no_unknown_member() {
    let diagnostics = rejected(r#"{"format_version": "1.14.0", "author": "x"}"#);
    assert_eq!(
        codes_at(&diagnostics),
        [at("dialogue/no_payload", "minecraft:npc_dialogue")]
    );
}

#[test]
fn a_dropped_scene_reports_no_unknown_member() {
    let document = loads(&file_of(r#"{"scene_tag": "a", "custom": 1}"#));
    assert_eq!(document.diagnostics().len(), 1);
    // a kept error
    assert_eq!(
        names(document.diagnostics(), Severity::Error),
        ["dialogue/no_text"]
    );
}
