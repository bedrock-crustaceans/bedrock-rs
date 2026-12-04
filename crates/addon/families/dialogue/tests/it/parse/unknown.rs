//! The members the game never reads: kept at their level of the document.

use bedrock_addon_json::{JsonPath, Value};

use crate::common::*;

#[test]
fn unknown_members_are_kept_at_their_level() {
    let document = loads(&fixture_text("unknown_members/dialogue/unknown.json"));
    // A member literally named "extra" is an unknown member like any other.
    let unknown = document.unknown();
    let root = JsonPath::new();
    assert_eq!(unknown.get(&root, "extra").and_then(Value::as_i64), Some(1));
    assert!(unknown.get(&root, "author").is_some());
    assert_eq!(unknown.members_at(&root).count(), 2);
    let payload = root.child("minecraft:npc_dialogue");
    assert_eq!(
        unknown
            .members_at(&payload)
            .map(|(k, _)| k)
            .collect::<Vec<_>>(),
        ["notes"]
    );
    let scene = payload.child("scenes").index(0);
    assert_eq!(
        unknown
            .members_at(&scene)
            .map(|(k, _)| k)
            .collect::<Vec<_>>(),
        ["custom"]
    );
    let button = scene.child("buttons").index(0);
    assert_eq!(
        unknown
            .members_at(&button)
            .map(|(k, _)| k)
            .collect::<Vec<_>>(),
        ["icon"]
    );
}

#[test]
fn known_members_are_never_unknown() {
    let document = loads(
        r#"{"format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": [
            {"scene_tag": "a", "npc_name": "n", "text": "x", "buttons": [{"name": "b", "url": "u"}, {"name": "c", "commands": []}],
             "on_open_commands": [], "on_close_commands": []}]}}"#,
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    // No level of the document, scenes and buttons included, keeps a member.
    assert!(document.unknown().is_empty());
}
