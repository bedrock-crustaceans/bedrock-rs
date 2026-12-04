//! The findings of the definition table: duplicates, bases that do not resolve, cycles and
//! invalid child names.

use bedrock_addon_core::diagnostic::{Severity, codes};

use crate::common::*;

#[test]
fn invalid_child_names_are_a_kept_error() {
    let stack = check("invalid_child_names");
    // the game logs it at the content log's error level and merges the file all the same
    // (`UIResourcePackMergeStrategy::mergeFiles`, `_contentLog(true, 3, 33)`):
    // a kept error, and the file's definitions load.
    let finding = stack
        .ui()
        .diagnostics()
        .find(|d| d.code.id() == "json_ui/invalid_names")
        .expect("the invalid names finding");
    assert_eq!(finding.severity, Severity::Error);
    assert!(finding.kept, "{finding}");
    assert!(!finding.rejects());
    assert!(stack.ui().get("a", "root").is_some());
}

#[test]
fn an_empty_child_name_is_invalid() {
    let stack = one_file(
        r#"{ "namespace": "a", "leaf": { "type": "label", "text": "t" },
            "root": { "type": "panel", "controls": [ { "@a.leaf": {} }, { "x@a.leaf": {} } ] } }"#,
    );
    let texts = texts(&stack, "json_ui/invalid_names");
    assert_eq!(texts.len(), 1);
    assert!(
        texts[0].contains("Controls:\n\nFile name:ui/a.json"),
        "{:?}",
        texts[0]
    );
    // unique, non-empty names are fine
    let stack = one_file(
        r#"{ "namespace": "a", "leaf": { "type": "label", "text": "t" },
            "root": { "type": "panel", "controls": [ { "y@a.leaf": {} }, { "x@a.leaf": {} } ] } }"#,
    );
    assert!(findings(&stack).is_empty());
}

/// The game stops its walk silently; we report each member of the cycle.
#[test]
fn a_cycle_of_bases_is_reported() {
    check("cycle");
}

#[test]
fn a_definition_that_names_itself_is_a_cycle() {
    let stack = one_file(r#"{ "namespace": "a", "k@a.k": { "type": "panel" } }"#);
    assert_eq!(texts(&stack, "core/reference_cycle").len(), 1);
}

/// The game is silent at load and logs "Type not specified (or @-base not found)" when a
/// screen creates the control; we report the base at load.
#[test]
fn a_base_that_does_not_resolve_is_reported() {
    let stack = check("missing_base");
    let missing = stack
        .ui()
        .diagnostics()
        .find(|d| d.is(&codes::UNRESOLVED_REFERENCE))
        .unwrap();
    assert!(
        missing.to_string().ends_with(": ui definition 'a.nope'"),
        "{missing}"
    );
}

/// The game keeps the first definition silently; we report the later one.
#[test]
fn a_duplicate_definition_is_reported_in_the_later_file() {
    let stack = check("duplicate_across_files");
    let duplicate = stack.ui().diagnostics().next().unwrap();
    assert_eq!(
        duplicate.location.path.as_ref().unwrap().as_str(),
        "ui/b.json"
    );
}

#[test]
fn a_missing_base_is_reported_along_the_whole_chain() {
    let stack =
        one_file(r#"{ "namespace": "a", "k@j": { "type": "panel" }, "j@gone": { "layer": 1 } }"#);
    assert_eq!(texts(&stack, "core/unresolved_reference").len(), 2);
}

/// One pack with a duplicate definition, a base that does not resolve, a cycle, and a
/// definition the game could not create.
fn table_with_every_finding() -> UiStack {
    pack_with(&[
        (
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["ui/a.json", "ui/b.json"] }"#,
        ),
        (
            "ui/a.json",
            r#"{ "namespace": "a", "leaf": { "type": "label", "text": "1" },
                "k@a.nope": {}, "c@a.c": { "type": "panel" } }"#,
        ),
        (
            "ui/b.json",
            r#"{ "namespace": "a", "leaf": { "type": "label", "text": "2" } }"#,
        ),
    ])
}

/// The definition table's own findings (a duplicate, a missing base, a cycle) are the crate's
/// (vanilla is silent at load), and the control-creation texts are what the game logs only
/// when a screen builds the control: every one is an information.
#[test]
fn the_table_and_control_creation_findings_are_informations() {
    let stack = table_with_every_finding();
    let found: Vec<(&str, Severity)> = stack
        .ui()
        .diagnostics()
        .map(|d| (d.code.id(), d.severity))
        .collect();
    let names: Vec<&str> = found.iter().map(|(name, _)| *name).collect();
    for code in [
        "core/duplicate_identifier",
        "core/unresolved_reference",
        "core/reference_cycle",
        "json_ui/type_not_specified",
    ] {
        assert!(names.contains(&code), "{code}: {found:#?}");
    }
    assert!(
        found
            .iter()
            .all(|(_, severity)| *severity == Severity::Info),
        "{found:#?}"
    );
}

/// A creation-time text carries the note that says when the game would log it.
#[test]
fn a_control_creation_text_says_when_the_game_logs_it() {
    let stack = table_with_every_finding();
    let creation = stack
        .ui()
        .diagnostics()
        .find(|d| d.code.id() == "json_ui/type_not_specified")
        .unwrap();
    assert_eq!(
        creation
            .detail
            .as_deref()
            .map(ToString::to_string)
            .as_deref(),
        Some(": the game logs this only when a screen creates the control")
    );
}
