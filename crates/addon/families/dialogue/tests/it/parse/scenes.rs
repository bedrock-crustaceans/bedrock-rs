//! The members of a scene: its tag, the NPC's name and the text, the vanilla files, and what
//! drops a scene without a word.

use bedrock_addon_core::version::SemVersion;
use bedrock_addon_family_dialogue::{Button, DialogueText};

use crate::common::*;

#[test]
fn the_game_s_test_file_of_1_14_loads_its_three_scenes() {
    let registry = load_fixture("vanilla_test_1_14");
    let test_scene = scene(&registry, "test_scene");
    assert_eq!(test_scene.npc_name, Some(plain("Test")));
    assert_eq!(test_scene.text, plain("This is a test scene."));
    assert_eq!(test_scene.buttons, None);
    let no_button = scene(&registry, "no_button_test");
    assert_eq!(
        no_button.on_open_commands,
        Some(vec![command("/give @initiator emerald")])
    );
    assert_eq!(no_button.on_close_commands, None);
    let give = scene(&registry, "give_emerald_scene");
    let buttons = give.buttons.as_ref().expect("buttons");
    assert_eq!(buttons.len(), 1);
    let Button {
        name,
        commands,
        url,
        ..
    } = &buttons[0];
    assert_eq!(name, &plain("Yes"));
    assert_eq!(commands, &Some(vec![command("/give @initiator emerald")]));
    assert_eq!(url, &None);
    let file = loads(&fixture_text(
        "vanilla_test_1_14/dialogue/vanilla_test.json",
    ));
    assert_eq!(file.format_version, SemVersion::new(1, 14, 0));
    assert_eq!(file.scenes.len(), 3);
}

#[test]
fn the_game_s_test_file_of_1_17_loads_a_scene_without_actions() {
    let registry = load_fixture("vanilla_test_1_17");
    let ducky = scene(&registry, "ducky_scene");
    assert_eq!(ducky.npc_name, Some(plain("Ducky")));
    assert_eq!(ducky.buttons, Some(vec![]));
    assert!(ducky.actions().is_empty());
    let file = loads(&fixture_text("vanilla_test_1_17/dialogue/ducky.json"));
    assert_eq!(file.format_version, SemVersion::new(1, 17, 0));
}

#[test]
fn an_empty_scene_tag_drops_its_scene_silently_and_a_number_tag_with_a_finding() {
    let registry = load_fixture("empty_scene_tag");
    // The empty tag: no scene, no rejection, no finding at any level.
    assert_eq!(registry.diagnostics().count(), 1);
    assert_eq!(registry.rejected().len(), 1);
    assert_eq!(registry.rejected()[0].origin.key, None);
    assert_eq!(scene(&registry, "kept").text, plain("Kept."));
}

#[test]
fn a_scene_of_an_empty_tag_is_dropped_without_a_finding() {
    let document = loads(&file_of(r#"{"scene_tag": "", "text": "x"}"#));
    assert!(document.scenes.is_empty());
    assert!(document.diagnostics().is_empty());
}

#[test]
fn scene_tags_are_case_sensitive() {
    let document = loads(&file_of(
        r#"{"scene_tag": "a", "text": "x"}, {"scene_tag": "A", "text": "x"}"#,
    ));
    assert_eq!(document.scenes.len(), 2);
    assert!(document.diagnostics().is_empty());
}

#[test]
fn an_npc_name_is_a_string_or_any_object_and_null_is_absent() {
    assert_eq!(
        one_scene(r#"{"scene_tag": "a", "text": "x"}"#).0.npc_name,
        None
    );
    assert_eq!(
        one_scene(r#"{"scene_tag": "a", "npc_name": null, "text": "x"}"#)
            .0
            .npc_name,
        None
    );
    assert_eq!(
        one_scene(r#"{"scene_tag": "a", "npc_name": "", "text": "x"}"#)
            .0
            .npc_name,
        Some(DialogueText::Plain(String::new()))
    );
    assert!(matches!(
        one_scene(r#"{"scene_tag": "a", "npc_name": {}, "text": "x"}"#)
            .0
            .npc_name,
        Some(DialogueText::Raw(_))
    ));
}

#[test]
fn a_number_npc_name_drops_the_scene_and_an_object_one_is_kept_as_json_text() {
    let registry = load_fixture("npc_name_invalid");
    assert_eq!(
        scene(&registry, "object_name")
            .npc_name
            .as_ref()
            .map(DialogueText::stored)
            .as_deref(),
        Some("{\"foo\":1}\n")
    );
    assert_eq!(
        registry.rejected()[0].origin.key.as_deref(),
        None,
        "the name is checked before the tag is read"
    );
}

#[test]
fn a_text_is_a_string_or_any_object() {
    let text = |value: &str| one_scene(&format!(r#"{{"scene_tag": "a", "text": {value}}}"#));
    let (scene, diagnostics) = text(r#""plain""#);
    assert_eq!(scene.text, DialogueText::Plain("plain".to_owned()));
    assert!(diagnostics.is_empty());
    let (scene, diagnostics) = text(r#""""#);
    assert_eq!(scene.text, DialogueText::Plain(String::new()));
    assert!(diagnostics.is_empty());
    let (scene, diagnostics) = text(r#"{"anything": [1, 2]}"#);
    assert_eq!(scene.text.stored(), "{\"anything\":[1,2]}\n");
    assert!(diagnostics.is_empty());
}

#[test]
fn a_text_of_another_type_is_coerced_to_a_string() {
    for (value, coerced) in [
        ("true", "true"),
        ("false", "false"),
        ("0", ""),
        ("1.5", ""),
        (r#"["a"]"#, ""),
    ] {
        let (scene, _) = one_scene(&format!(r#"{{"scene_tag": "a", "text": {value}}}"#));
        assert_eq!(
            scene.text,
            DialogueText::Plain(coerced.to_owned()),
            "{value}"
        );
    }
}

#[test]
fn texts_of_other_types_load_coerced_as_as_string_does() {
    let registry = load_fixture("text_coercion");
    assert_eq!(scene(&registry, "true").text, plain("true"));
    assert_eq!(scene(&registry, "false").text, plain("false"));
    assert_eq!(scene(&registry, "number").text, plain(""));
    assert_eq!(scene(&registry, "array").text, plain(""));
}

#[test]
fn a_raw_text_text_and_npc_name_are_kept_as_json_text() {
    let registry = load_fixture("rawtext_objects");
    let rawtext = scene(&registry, "rawtext");
    assert!(matches!(rawtext.text, DialogueText::Raw(_)));
    assert_eq!(
        rawtext.text.stored(),
        "{\"rawtext\":[{\"text\":\"Hello \"},{\"translate\":\"npc.greeting\",\"with\":[\"Steve\"]}]}\n"
    );
    assert_eq!(
        rawtext
            .npc_name
            .as_ref()
            .map(DialogueText::stored)
            .as_deref(),
        Some("{\"rawtext\":[{\"translate\":\"npc.name\"}]}\n")
    );
}

#[test]
fn a_raw_text_text_is_stored_with_the_fast_writer_s_newline() {
    let registry = load_fixture("rawtext_trailing_newline");
    assert_eq!(
        scene(&registry, "newline").text.stored(),
        "{\"rawtext\":[{\"text\":\"x\"}]}\n"
    );
}

#[test]
fn the_stored_text_of_an_object_has_its_members_in_key_order() {
    // `Json::Value` keeps object members in a sorted map, so `FastWriter` writes them by key;
    // nested objects too, arrays in their own order.
    let (scene, _) = one_scene(
        r#"{"scene_tag": "a", "text": {"with": ["b", "a"], "translate": "k", "nested": {"z": 1, "a": {"y": true, "x": null}}}}"#,
    );
    assert_eq!(
        scene.text.stored(),
        "{\"nested\":{\"a\":{\"x\":null,\"y\":true},\"z\":1},\"translate\":\"k\",\"with\":[\"b\",\"a\"]}\n"
    );
}

#[test]
fn an_object_text_keeps_the_author_s_member_order() {
    // The value itself keeps the author's order for write-back.
    let (scene, _) = one_scene(
        r#"{"scene_tag": "a", "text": {"with": ["b", "a"], "translate": "k", "nested": {"z": 1, "a": {"y": true, "x": null}}}}"#,
    );
    let DialogueText::Raw(value) = &scene.text else {
        panic!("{:?}", scene.text);
    };
    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["with", "translate", "nested"]);
}

#[test]
fn scene_texts_and_names_of_any_length_load() {
    // `npc::MAX_NAME_LENGTH` (32) plays no part at load: names and texts of any length load.
    let long = "x".repeat(200);
    let (scene, diagnostics) = one_scene(&format!(
        r#"{{"scene_tag": "{long}", "npc_name": "{long}", "text": "{long}"}}"#
    ));
    assert_eq!(scene.text, DialogueText::Plain(long.clone()));
    assert_eq!(scene.npc_name, Some(DialogueText::Plain(long)));
    assert!(diagnostics.is_empty());
}
