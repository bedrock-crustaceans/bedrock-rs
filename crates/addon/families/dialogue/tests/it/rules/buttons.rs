//! The rules that drop a button or, past six buttons, the scene: their order and their texts.

use bedrock_addon_core::diagnostic::{Code, Severity, codes};
use bedrock_addon_family_dialogue::DialogueText;

use crate::common::*;

#[test]
fn a_non_string_command_drops_the_whole_button() {
    let registry = load_fixture("button_command_type");
    let typed = scene(&registry, "typed");
    let kept = typed.buttons.as_deref().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].name, DialogueText::Plain("Fine".to_owned()));
}

#[test]
fn a_button_name_that_is_absent_or_null_is_missing_and_another_type_invalid() {
    for (button, missing) in [
        (r"{}", true),
        (r#"{"name": null}"#, true),
        (r"5", true),
        (r#"{"name": true}"#, false),
        (r#"{"name": 1.5}"#, false),
        (r#"{"name": ["a"]}"#, false),
    ] {
        let (scene, diagnostics) = with_buttons(button);
        assert_eq!(scene.buttons.as_deref(), Some(&[][..]), "{button}");
        assert_eq!(kept_error_texts(&diagnostics), [NO_NAME], "{button}");
        let code = &diagnostics.iter().next().unwrap().code;
        assert_eq!(
            matches!(code.id(), "dialogue/no_button_name_missing_required_field"),
            missing,
            "{button}: {code:?}"
        );
        assert_eq!(
            matches!(code.id(), "dialogue/no_button_name_invalid_type"),
            !missing,
            "{button}: {code:?}"
        );
    }
}

#[test]
fn a_button_with_commands_and_a_url_is_dropped_whatever_their_types() {
    // Both non-null: dropped before either type is looked at.
    for button in [
        r#"{"name": "b", "commands": [], "url": ""}"#,
        r#"{"name": "b", "commands": "x", "url": 5}"#,
        r#"{"name": "b", "commands": 1, "url": "https://x"}"#,
    ] {
        let (scene, diagnostics) = with_buttons(button);
        assert_eq!(scene.buttons.as_deref(), Some(&[][..]), "{button}");
        assert_eq!(kept_error_texts(&diagnostics), [BOTH], "{button}");
        assert_eq!(
            codes_at(&diagnostics),
            [at(
                "dialogue/commands_and_url",
                "minecraft:npc_dialogue/scenes/0/buttons/0"
            )],
            "{button}"
        );
    }
}

#[test]
fn a_button_s_name_is_checked_before_its_commands_and_url() {
    let (_, diagnostics) = with_buttons(r#"{"commands": [], "url": ""}"#);
    assert_eq!(kept_error_texts(&diagnostics), [NO_NAME]);
    assert_eq!(
        codes_at(&diagnostics),
        [at(
            "dialogue/no_button_name_missing_required_field",
            "minecraft:npc_dialogue/scenes/0/buttons/0/name"
        )]
    );
}

#[test]
fn a_button_with_a_command_list_and_a_url_is_dropped() {
    let registry = load_fixture("commands_and_url");
    assert!(buttons_of(&registry, "both").is_empty());
}

#[test]
fn a_url_that_is_not_a_string_drops_the_button() {
    let (_, diagnostics) = with_buttons(r#"{"name": "b", "url": []}"#);
    assert_eq!(
        kept_error_texts(&diagnostics),
        ["JSON: a.json has an error: \n The URL needs to be a string type. Skipping button..."]
    );
    assert_eq!(
        codes_at(&diagnostics),
        [at(
            "dialogue/url_type",
            "minecraft:npc_dialogue/scenes/0/buttons/0/url"
        )]
    );
}

#[test]
fn a_button_of_an_empty_name_is_still_checked_for_its_url() {
    // An empty name is looked at only after the button parsed: its other rules still speak.
    let (scene, diagnostics) = with_buttons(r#"{"name": "", "url": 5}"#);
    assert_eq!(scene.buttons.as_deref(), Some(&[][..]));
    assert_eq!(
        kept_error_texts(&diagnostics),
        ["JSON: a.json has an error: \n The URL needs to be a string type. Skipping button..."]
    );
    assert_eq!(
        codes_at(&diagnostics),
        [at(
            "dialogue/url_type",
            "minecraft:npc_dialogue/scenes/0/buttons/0/url"
        )]
    );
}

#[test]
fn only_valid_buttons_count_towards_the_six() {
    let registry = load_fixture("button_count_valid_only");
    let kept = buttons_of(&registry, "eight_with_two_nameless");
    let names: Vec<String> = kept.iter().map(|b| b.name.stored()).collect();
    assert_eq!(
        names,
        [
            "Button 1", "Button 2", "Button 3", "Button 4", "Button 5", "Button 6"
        ]
    );
    assert_eq!(
        registry.rejected()[0].origin.key.as_deref(),
        Some("seven_valid")
    );
}

#[test]
fn the_button_count_is_checked_before_the_open_and_close_commands() {
    let document = loads(&file_of(&format!(
        r#"{{"scene_tag": "a", "text": "x", "buttons": [{}], "on_open_commands": [5]}}"#,
        named_buttons(7)
    )));
    assert_eq!(
        codes_at(document.diagnostics()),
        [at(
            "dialogue/max_buttons",
            "minecraft:npc_dialogue/scenes/0/buttons"
        )]
    );
}

/// The game cuts the label without a word; we report the cut as a `ClampedValue` info.
#[test]
fn a_cut_label_is_a_clamped_value_info() {
    let registry = load_fixture("button_label_cut");
    let labels = scene(&registry, "labels");
    let found: Vec<_> = labels
        .diagnostics()
        .iter()
        .map(|d| (d.code.clone(), d.severity))
        .collect();
    assert_eq!(found, [(Code::from(&codes::CLAMPED_VALUE), Severity::Info)]);
}
