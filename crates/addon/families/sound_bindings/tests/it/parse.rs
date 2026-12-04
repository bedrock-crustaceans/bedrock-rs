//! Reading `sounds.json`: the typed value and what its `base` chains reach.

use bedrock_addon_family_sound_bindings::SoundBindings;

use bedrock_addon_test_support::json::strict as json;

// The reach of each `base` chain is worked out at the read; a table edited afterwards is
// resolved again by the caller.
#[test]
fn editing_a_base_and_resolving_the_bases_again_changes_the_inherited_sound() {
    fn name(sound: Option<&bedrock_addon_family_sound_bindings::SoundRef>) -> Option<&str> {
        sound.map(|sound| sound.sound.as_str())
    }
    let text = r#"{
        "block_sounds": {
            "stone": {"events": {"break": "dig.stone"}},
            "wood": {"base": "stone", "events": {"hit": "hit.wood"}},
            "plain": {"events": {"place": "use.plain"}}},
        "interactive_sounds": {"block_sounds": {
            "stone": {"events": {"fall": "fall.stone"}},
            "plain": {"events": {"jump": "jump.plain"}}}}}"#;
    let mut bindings = SoundBindings::from_json(json(text));
    assert_eq!(
        name(bindings.block_sound("wood", "break")),
        Some("dig.stone")
    );
    assert_eq!(name(bindings.block_sound("plain", "break")), None);
    assert_eq!(
        name(bindings.interactive_block_sound("plain", "fall")),
        None
    );

    bindings.block_sounds["plain"].base = "wood".to_owned();
    bindings.block_sounds["wood"].base = String::new();
    bindings.interactive_sounds.block_sounds["plain"].base = "stone".to_owned();
    bindings.resolve_block_bases();

    assert_eq!(
        name(bindings.block_sound("plain", "hit")),
        Some("hit.wood"),
        "`plain` takes the events of its new base"
    );
    assert_eq!(
        name(bindings.block_sound("plain", "break")),
        None,
        "`wood` has no base any more, so neither it nor `plain` reaches `stone`"
    );
    assert_eq!(name(bindings.block_sound("wood", "break")), None);
    assert_eq!(
        name(bindings.block_sound("plain", "place")),
        Some("use.plain")
    );
    assert_eq!(
        name(bindings.interactive_block_sound("plain", "fall")),
        Some("fall.stone"),
        "the interactive table is resolved too"
    );
}
