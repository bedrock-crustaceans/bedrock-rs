//! The commands of a button and of a scene's open and close lists: how each is stored and the
//! command version it runs with.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::{CURRENT_COMMAND_VERSION, MinEngineVersion};
use bedrock_addon_family_dialogue::{ActionMode, DialogueFile, NpcAction};

use crate::common::*;

#[test]
fn commands_are_trimmed_and_blank_ones_dropped() {
    let registry = load_fixture("command_trim");
    let trim = scene(&registry, "trim");
    let actions = trim.actions();
    assert_eq!(actions[0].text(), "/say a\n/say b\n");
    assert_eq!(
        buttons_of(&registry, "trim")[0].commands,
        Some(vec![command("/say a"), command("/say b")])
    );
    assert_eq!(trim.on_open_commands, Some(vec![command("/say open")]));
    assert_eq!(actions[1].text(), "/say open\n");
}

#[test]
fn a_command_keeps_its_leading_slash_and_inner_whitespace() {
    let (scene, _) =
        with_buttons(r#"{"name": "b", "commands": ["/say  a b ", "say c", "\r\n\t "]}"#);
    let raw: Vec<&str> = scene.buttons.as_deref().unwrap()[0]
        .commands
        .as_deref()
        .unwrap()
        .iter()
        .map(|c| c.raw.as_str())
        .collect();
    assert_eq!(raw, ["/say  a b", "say c"]);
}

#[test]
fn an_empty_close_command_list_is_one_action() {
    let registry = load_fixture("on_open_not_array");
    let lists = scene(&registry, "lists");
    assert_eq!(lists.on_close_commands, Some(vec![]));
    assert_eq!(
        lists.actions(),
        [NpcAction::Command {
            mode: ActionMode::OnClose,
            button_name: plain(""),
            commands: vec![],
        }]
    );
}

#[test]
fn open_and_close_lists_that_are_not_arrays_are_ignored() {
    for list in ["5", r#""say""#, "{}", "null"] {
        let (scene, diagnostics) = one_scene(&format!(
            r#"{{"scene_tag": "a", "text": "x", "on_open_commands": {list}, "on_close_commands": {list}}}"#
        ));
        assert_eq!(scene.on_open_commands, None, "{list}");
        assert_eq!(scene.on_close_commands, None, "{list}");
        assert!(diagnostics.is_empty(), "{list}");
    }
}

#[test]
fn a_command_carries_the_command_version_of_the_pack_s_min_engine_version() {
    // The file says 1.17.0; a pack without `min_engine_version` gets the current one.
    let text =
        fixture_text("command_version_from_pack/stack/0_engine_1_19_0/dialogue/versioned.json");
    let path = PackPath::new("dialogue/versioned.json").unwrap();
    let parse = |cx| DialogueFile::parse(&path, text.as_bytes(), &cx).unwrap();
    let unset = parse(context_at(None));
    assert_eq!(
        unset.scenes[0].on_open_commands.as_ref().unwrap()[0].version,
        CURRENT_COMMAND_VERSION
    );
    let old = parse(context_at(Some(MinEngineVersion::new(1, 17, 0))));
    assert_eq!(
        old.scenes[0].on_open_commands.as_ref().unwrap()[0].version,
        15
    );
}
