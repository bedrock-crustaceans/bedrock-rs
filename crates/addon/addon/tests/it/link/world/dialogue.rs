//! What a dialogue names that nothing checks: its commands, compiled when an action runs, and
//! its translation keys.

use bedrock_addon::load::LoadOptions;

use super::super::common::stacks;
use super::common::tells_no_reference;

/// The commands of a dialogue are compiled when the action runs, and nothing looks a
/// translation key up.
#[test]
fn the_commands_and_the_translation_keys_of_a_dialogue_are_not_checked() {
    let dialogue = r#"{"format_version": "1.17.0", "minecraft:npc_dialogue": {"scenes": [{"scene_tag": "demo_scene", "npc_name": {"rawtext": [{"translate": "demo.no.such.key"}]}, "text": {"rawtext": [{"translate": "demo.no.such.key"}]}, "on_open_commands": ["/no_such_command"], "on_close_commands": ["/function demo/gone"], "buttons": [{"name": {"rawtext": [{"translate": "demo.no.such.key"}]}, "commands": ["/no_such_command now"]}]}]}}"#;
    let set = stacks(
        &[("dialogue/scene.json", dialogue)],
        &[],
        LoadOptions::default(),
    );
    let scenes = set.behavior.dialogue();
    assert_eq!(scenes.len(), 1, "{:#?}", scenes.rejected());
    tells_no_reference(scenes.diagnostics(), &set.link());
}
