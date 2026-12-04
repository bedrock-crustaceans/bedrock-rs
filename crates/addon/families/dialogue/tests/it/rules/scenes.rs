//! The rules that drop a scene, in the game's order, and the findings of the members it reads
//! another way than written.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_family_dialogue::codes as dialogue_codes;

use crate::common::*;

#[test]
fn a_missing_or_null_text_drops_the_scene() {
    let registry = load_fixture("missing_text");
    let rejected = registry.rejected();
    assert_eq!(rejected[0].origin.key.as_deref(), Some("absent"));
    assert_eq!(rejected[1].origin.key.as_deref(), Some("null"));
}

#[test]
fn an_absent_or_null_scene_tag_is_a_missing_field_and_another_type_an_invalid_type() {
    for (scene, missing) in [
        (r#"{"text": "x"}"#, true),
        (r#"{"scene_tag": null, "text": "x"}"#, true),
        (r#"{"scene_tag": true, "text": "x"}"#, false),
        (r#"{"scene_tag": ["a"], "text": "x"}"#, false),
        (r#"{"scene_tag": {"a": 1}, "text": "x"}"#, false),
    ] {
        let registry = registry_of_one(&file_of(scene));
        assert!(registry.is_empty(), "{scene}");
        let error = registry.diagnostics().next().expect("the tag rule");
        assert_eq!(error.severity, Severity::Error, "{scene}");
        assert_eq!(
            error
                .code
                .is(&dialogue_codes::NO_SCENE_TAG_MISSING_REQUIRED_FIELD),
            missing,
            "{scene}: {:?}",
            error.code
        );
        assert_eq!(
            error.code.is(&dialogue_codes::NO_SCENE_TAG_INVALID_TYPE),
            !missing,
            "{scene}: {:?}",
            error.code
        );
    }
}

#[test]
fn an_npc_name_of_another_type_drops_the_scene() {
    for name in ["5", "1.5", "true", "false", "[]", r#"["a"]"#] {
        let document = loads(&file_of(&format!(
            r#"{{"scene_tag": "a", "npc_name": {name}, "text": "x"}}"#
        )));
        assert!(document.scenes.is_empty(), "{name}");
        assert_eq!(
            document
                .diagnostics()
                .iter()
                .map(|d| d.code.to_string())
                .collect::<Vec<_>>(),
            [
                "JSON: a.json has an error: \n The 'name' of an NPC must be a string or rawtext object. Skipping scene..."
            ],
            "{name}"
        );
        assert_eq!(
            codes_at(document.diagnostics()),
            [at(
                "dialogue/npc_name",
                "minecraft:npc_dialogue/scenes/0/npc_name"
            )],
            "{name}"
        );
    }
}

#[test]
fn the_npc_name_is_checked_before_the_scene_tag() {
    let registry = load_fixture("npc_name_before_scene_tag");
    assert_eq!(registry.diagnostics().count(), 1);
}

#[test]
fn a_scene_that_is_not_an_object_fails_the_scene_tag_rule_only() {
    let registry = load_fixture("non_object_scene");
    assert_eq!(registry.diagnostics().count(), 1);
}

#[test]
fn a_scene_of_an_empty_tag_is_still_checked_for_its_text() {
    // The scene parser accepts the empty tag; `parseFile` drops the scene afterwards, so a
    // missing text is still reported.
    let document = loads(&file_of(r#"{"scene_tag": ""}"#));
    assert!(document.scenes.is_empty());
    assert_eq!(
        document
            .diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect::<Vec<_>>(),
        [
            "JSON: a.json has an error: \n Each scene needs a 'text' value to display to the reader, was not found. Skipping scene..."
        ]
    );
    assert_eq!(
        codes_at(document.diagnostics()),
        [at(
            "dialogue/no_text",
            "minecraft:npc_dialogue/scenes/0/text"
        )]
    );
}

/// Read as a file, the file loads without the scene a rule drops and the rule's text is a kept
/// error (`NpcDialogueStorage::parseFile` skips the scene and goes on).
#[test]
fn a_dropped_scene_is_a_kept_error_of_the_file() {
    let document = loads(&file_of(
        r#"{"scene_tag": "a"}, {"scene_tag": "b", "text": "kept"}"#,
    ));
    assert_eq!(document.scenes.len(), 1);
    assert!(!document.diagnostics().has_errors());
    let kept: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| d.severity == Severity::Error && d.kept)
        .map(|d| d.code.id())
        .collect();
    assert_eq!(kept, ["dialogue/no_text"]);
}

/// The scene is the registry's document, so a rule that drops it is an error there and the
/// scene is listed in `rejected()`.
#[test]
fn a_dropped_scene_is_an_error_of_the_registry() {
    let registry = registry_of_one(&file_of(
        r#"{"scene_tag": "a"}, {"scene_tag": "b", "text": "kept"}"#,
    ));
    assert_eq!(registry.len(), 1);
    assert_eq!(registry.rejected().len(), 1);
    assert!(registry.rejected()[0].diagnostics.has_errors());
    let errors: Vec<_> = registry
        .diagnostics()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.code.id())
        .collect();
    assert_eq!(errors, ["dialogue/no_text"]);
}

#[test]
fn the_registry_reports_the_findings_of_a_scene_dropped_for_its_empty_tag_and_of_the_file() {
    let text = r#"{"format_version": "beta", "author": "x", "minecraft:npc_dialogue": {"scenes": [
        {"scene_tag": "", "text": "x", "buttons": [{"name": 1}], "on_open_commands": [2]}]}}"#;
    let registry = registry_of_one(text);
    assert!(registry.is_empty());
    assert!(registry.rejected().is_empty());
    let found: Vec<_> = registry
        .diagnostics()
        .map(|d| (d.code.id(), d.severity, d.location.path.is_some()))
        .collect();
    assert_eq!(
        found,
        [
            // the beta version is ours (an information), the two command lines the game's
            // (kept errors)
            ("core/invalid_value", Severity::Info, true),
            ("core/unrecognized_field", Severity::Info, true),
            (
                "dialogue/no_button_name_invalid_type",
                Severity::Error,
                true
            ),
            ("dialogue/scene_command_type", Severity::Error, true),
        ]
    );
}

/// The game coerces the text without a word; we report it as an `InvalidType` info of the
/// scene.
#[test]
fn a_coerced_text_is_an_invalid_type_info_of_its_scene() {
    let registry = load_fixture("text_coercion");
    let coerced = scene(&registry, "number");
    assert_eq!(
        names(coerced.diagnostics(), Severity::Info),
        ["core/invalid_type"]
    );
    assert!(
        coerced
            .diagnostics()
            .iter()
            .next()
            .is_some_and(|d| d.code.is(&codes::INVALID_TYPE))
    );
}

#[test]
fn a_coerced_text_is_an_invalid_type_info() {
    for value in ["true", "false", "0", "1.5", r#"["a"]"#] {
        let (_, diagnostics) = one_scene(&format!(r#"{{"scene_tag": "a", "text": {value}}}"#));
        assert_eq!(
            names(&diagnostics, Severity::Info),
            ["core/invalid_type"],
            "{value}"
        );
    }
}
