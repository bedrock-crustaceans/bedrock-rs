//! The buttons of a scene: their names and the label each shows, their commands and URL, and
//! the lists that are not read.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_family_dialogue::{Button, DialogueText};
use bedrock_addon_json::{Object, Value};

use crate::common::*;

/// The label of a scene's one button named `name` (JSON), and the codes of the file's findings.
fn label_of(name: &str) -> (String, Vec<&'static str>) {
    let (scene, diagnostics): (_, Diagnostics) = with_buttons(&format!(r#"{{"name": {name}}}"#));
    (
        scene.buttons.as_deref().unwrap()[0].label(),
        diagnostics.iter().map(|d| d.code.id()).collect::<Vec<_>>(),
    )
}

/// The label of a button named `name`.
fn label(name: DialogueText) -> String {
    Button::new(name).label()
}

/// The label of a button with the plain name `text`.
fn plain_label(text: &str) -> String {
    label(DialogueText::Plain(text.to_owned()))
}

#[test]
fn a_button_name_is_a_string_or_an_object_and_an_empty_one_drops_silently() {
    let registry = load_fixture("button_name_forms");
    let kept = buttons_of(&registry, "names");
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0].name.stored(), "{\"rawtext\":[{\"text\":\"Hi\"}]}\n");
    assert_eq!(kept[1].name, plain("Plain"));
}

#[test]
fn buttons_that_are_not_an_array_are_ignored() {
    for buttons in [r#""x""#, "5", "{}", "null", "true"] {
        let (scene, diagnostics) = one_scene(&format!(
            r#"{{"scene_tag": "a", "text": "x", "buttons": {buttons}}}"#
        ));
        assert_eq!(scene.buttons, None, "{buttons}");
        assert!(diagnostics.is_empty(), "{buttons}");
    }
}

#[test]
fn an_empty_button_list_is_kept() {
    let (scene, _) = with_buttons("");
    assert_eq!(scene.buttons, Some(vec![]));
}

#[test]
fn six_buttons_load() {
    let (scene, diagnostics) = with_buttons(&named_buttons(6));
    assert_eq!(scene.buttons.as_deref().map(<[_]>::len), Some(6));
    assert!(diagnostics.is_empty());
}

#[test]
fn a_button_of_an_empty_name_does_not_count_towards_the_six() {
    // Silently dropped empty names do not count.
    let seven_with_an_empty = format!(r#"{}, {{"name": ""}}"#, named_buttons(6));
    let (scene, diagnostics) = with_buttons(&seven_with_an_empty);
    assert_eq!(scene.buttons.as_deref().map(<[_]>::len), Some(6));
    assert!(diagnostics.is_empty());
}

#[test]
fn button_commands_that_are_not_an_array_are_ignored() {
    let registry = load_fixture("button_commands_not_array");
    let kept = buttons_of(&registry, "string_commands");
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].commands, None);
    assert_eq!(registry.diagnostics().count(), 0);
}

#[test]
fn a_null_commands_or_url_is_absent() {
    for button in [
        r#"{"name": "b", "commands": null, "url": "https://x"}"#,
        r#"{"name": "b", "commands": ["/say"], "url": null}"#,
    ] {
        let (scene, diagnostics) = with_buttons(button);
        assert_eq!(
            scene.buttons.as_deref().map(<[_]>::len),
            Some(1),
            "{button}"
        );
        assert!(diagnostics.is_empty(), "{button}");
    }
}

#[test]
fn a_long_button_name_is_kept_and_its_label_cut_to_16_code_points() {
    let registry = load_fixture("button_label_cut");
    let kept = buttons_of(&registry, "labels");
    assert_eq!(kept[0].name, plain("ABCDEFGHIJKLMNOPQRST"));
    assert_eq!(kept[0].label(), "ABCDEFGHIJKLMNOP");
    assert_eq!(kept[1].name, plain("ABCDEFGHIJKLMNOP"));
    assert_eq!(kept[1].label(), "ABCDEFGHIJKLMNOP");
    assert_eq!(registry.diagnostics().count(), 1);
}

#[test]
fn a_label_is_cut_to_16_code_points_not_bytes() {
    let e16 = "é".repeat(16);
    let e17 = "é".repeat(17);
    assert_eq!(label_of(&format!("\"{e16}\"")), (e16.clone(), vec![]));
    assert_eq!(
        label_of(&format!("\"{e17}\"")),
        (e16.clone(), vec!["core/clamped_value"])
    );
}

#[test]
fn a_raw_text_label_is_measured_by_its_evaluated_text() {
    // A short text in a long object is not cut.
    assert_eq!(
        label_of(r#"{"rawtext": [{"text": "Short"}, {"text": " label"}]}"#),
        ("Short label".to_owned(), vec![])
    );
    assert_eq!(
        label_of(r#"{"rawtext": [{"text": "ABCDEFGHIJKLMNOPQ"}]}"#),
        ("ABCDEFGHIJKLMNOP".to_owned(), vec!["core/clamped_value"])
    );
}

#[test]
fn an_object_name_that_is_not_raw_text_is_labelled_with_its_json() {
    assert_eq!(
        label_of(r#"{"foo": 1}"#),
        ("{\"foo\":1}\n".to_owned(), vec![])
    );
}

#[test]
fn a_raw_text_button_name_keeps_its_json_and_shows_the_evaluated_text() {
    let registry = load_fixture("button_rawtext_evaluated");
    let kept = buttons_of(&registry, "evaluated");
    assert_eq!(kept[0].name.stored(), "{\"rawtext\":[{\"text\":\"Hi\"}]}\n");
    assert_eq!(kept[0].label(), "Hi");
    assert_eq!(kept[1].label(), "not json");
}

#[test]
fn a_raw_text_label_joins_its_text_and_translate_parts() {
    // A string that spells a raw-text object is evaluated like an object name.
    assert_eq!(
        plain_label(r#"{"rawtext":[{"text":"A"},{"text":"B"}]}"#),
        "AB"
    );
    // A `translate` part shows its key; a part that is neither shows nothing; `text` wins.
    assert_eq!(
        plain_label(
            r#"{"rawtext":[{"translate":"k.e.y"},{"score":{}},{"text":"!","translate":"t"},5,{"text":7}]}"#
        ),
        "k.e.y!"
    );
    assert_eq!(plain_label(r#"{"rawtext":[]}"#), "");
}

#[test]
fn a_name_that_spells_no_raw_text_object_is_shown_as_written() {
    // Not a raw-text object: the string itself (cut to 16).
    assert_eq!(plain_label(r#"{"rawtext":5}"#), r#"{"rawtext":5}"#);
    assert_eq!(plain_label(r#"["rawtext"]"#), r#"["rawtext"]"#);
    assert_eq!(plain_label(r#"{"text":"x"}"#), r#"{"text":"x"}"#);
    assert_eq!(plain_label("{not json"), "{not json");
    assert_eq!(plain_label(""), "");
    assert_eq!(plain_label("12345678901234567"), "1234567890123456");
}

#[test]
fn an_object_json_cannot_spell_has_no_stored_text_and_no_label() {
    let mut object = Object::new();
    object.insert("x", Value::from(f64::INFINITY));
    let unspellable = DialogueText::Raw(Value::from(object));
    assert_eq!(unspellable.stored(), "");
    assert_eq!(label(unspellable), "");
}
