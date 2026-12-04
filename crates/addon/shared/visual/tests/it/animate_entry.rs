//! A `scripts.animate` entry: an animation's name, played always, or an object of names to
//! conditions, of which the game reads one member.

use bedrock_addon_core::molang::Molang;
use bedrock_addon_shared_visual::AnimateEntry;

use crate::common::*;

#[test]
fn the_string_form_is_always_played() {
    let entry: AnimateEntry = parse(r#""walk""#);
    assert_eq!(entry, AnimateEntry::Always("walk".to_owned()));
    assert_eq!(entry.name(), Some("walk"));
    assert!(entry.condition().is_none());
}

#[test]
fn the_object_form_keeps_its_key_as_written() {
    // Object-form `animate` keys are not lower-cased by the game.
    let entry: AnimateEntry = parse(r#"{ "Walk": "query.is_moving", "Idle": "1.0" }"#);
    assert_eq!(entry.name(), Some("Idle"), "`I` sorts before `W`");
    assert_eq!(expression(entry.condition()), Some("1.0"));
    assert_eq!(entry.ignored().collect::<Vec<_>>(), ["Walk"]);
}

#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_number_or_boolean_condition_is_kept_as_written() {
    let list: Vec<AnimateEntry> = parse(r#"[{ "walk": 1 }, { "idle": true }]"#);
    assert!(matches!(list[0].condition(), Some(Molang::Const(c)) if *c == 1.0));
    assert!(matches!(list[1].condition(), Some(Molang::Bool(true))));
}

#[test]
fn only_a_string_or_an_object_is_an_entry() {
    for json in ["5", "true", "null", "[]"] {
        assert!(read::<AnimateEntry>(json).is_none(), "{json}");
    }
}
