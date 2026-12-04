//! The registry the family's loader makes of one pack: one document per scene.

use bedrock_addon_core::pack_identity::PackSide;

use crate::common::*;

#[test]
fn a_scene_of_the_registry_says_which_file_and_pack_it_came_from() {
    let text = r#"{"format_version": "1.20.30", "minecraft:npc_dialogue": {"scenes": [
        {"scene_tag": "a", "text": 5, "buttons": [{"name": 1}]}]}}"#;
    let registry = registry_of(vec![(
        "dialogue/sub/a.json".to_owned(),
        text.as_bytes().to_vec(),
    )]);
    let a = scene(&registry, "a");
    assert_eq!(a.origin().key.as_deref(), Some("a"));
    assert_eq!(a.origin().side, PackSide::Behavior);
    assert_eq!(a.origin().pack.index(), Some(0));
    assert_eq!(a.version(), loads(text).version());
    assert_eq!(a.diagnostics().len(), 2);
    for finding in registry.diagnostics() {
        assert_eq!(
            finding
                .location
                .path
                .as_ref()
                .map(bedrock_addon_core::pack_identity::PackPath::as_str),
            Some("dialogue/sub/a.json")
        );
        assert_eq!(
            finding
                .location
                .pack
                .as_ref()
                .and_then(bedrock_addon_core::pack_identity::PackRef::index),
            Some(0)
        );
    }
}
