//! The rules of the open and close command lists, and what loading does not check.

use crate::common::*;

#[test]
fn a_number_in_the_open_commands_skips_that_command_only() {
    let registry = load_fixture("on_open_number");
    assert_eq!(
        scene(&registry, "open").on_open_commands,
        Some(vec![command("/say a"), command("/say b")])
    );
}

#[test]
fn a_command_of_another_type_in_an_open_or_close_list_is_skipped_with_its_list_s_name() {
    let (scene, diagnostics) = one_scene(
        r#"{"scene_tag": "a", "text": "x", "on_open_commands": [true, "/open"], "on_close_commands": ["/close", {}, []]}"#,
    );
    assert_eq!(
        kept_error_texts(&diagnostics),
        [
            "JSON: a.json has an error: \n Each command needs to be a string type. Skipping this on_open_command command...",
            "JSON: a.json has an error: \n Each command needs to be a string type. Skipping this on_close_command command...",
            "JSON: a.json has an error: \n Each command needs to be a string type. Skipping this on_close_command command...",
        ]
    );
    assert_eq!(
        codes_at(&diagnostics),
        [
            at(
                "dialogue/scene_command_type",
                "minecraft:npc_dialogue/scenes/0/on_open_commands/0"
            ),
            at(
                "dialogue/scene_command_type",
                "minecraft:npc_dialogue/scenes/0/on_close_commands/1"
            ),
            at(
                "dialogue/scene_command_type",
                "minecraft:npc_dialogue/scenes/0/on_close_commands/2"
            ),
        ]
    );
    assert_eq!(scene.on_open_commands.as_deref().map(<[_]>::len), Some(1));
    assert_eq!(scene.on_close_commands.as_deref().map(<[_]>::len), Some(1));
}

/// A command is stored raw and compiled when its action runs, so no command, selector, URL or
/// raw-text `translate` key is a load finding.
#[test]
fn commands_urls_and_lang_keys_are_not_checked_at_load() {
    let text = file_of(
        r#"{"scene_tag": "a",
            "npc_name": {"rawtext": [{"translate": "no.such.key"}]},
            "text": {"rawtext": [{"translate": "no.such.key", "with": ["x"]}, {"selector": "@nobody[bad"}]},
            "buttons": [
                {"name": "bad", "commands": ["/nosuchcommand 1 2 3", "not even a slash", "/say @e[type="]},
                {"name": "url", "url": "not a url"}],
            "on_open_commands": ["/dialogue open @s @initiator no_such_scene"],
            "on_close_commands": ["/function no/such/function"]}"#,
    );
    let document = loads(&text);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let scene = &document.scenes[0];
    let raw: Vec<&str> = scene.buttons.as_ref().unwrap()[0]
        .commands
        .as_ref()
        .unwrap()
        .iter()
        .map(|c| c.raw.as_str())
        .collect();
    assert_eq!(
        raw,
        ["/nosuchcommand 1 2 3", "not even a slash", "/say @e[type="]
    );
    let registry = registry_of_one(&text);
    assert_eq!(registry.diagnostics().count(), 0);
    assert_eq!(registry.len(), 1);
}
