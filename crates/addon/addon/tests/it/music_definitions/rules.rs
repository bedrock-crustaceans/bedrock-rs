//! The findings the content log prints for `sounds/music_definitions.json`, read out of a stack.

use bedrock_addon::diagnostic::Severity;

use super::common::{MUSIC, copies, describe, expect_clean, expect_one, found, music};

const COERCED: &str = r#"{"game": {"event_name": 5, "min_delay": "1", "max_delay": null, "play_in_order": "no", "odd": 1}}"#;

#[test]
fn an_empty_name_is_skipped_with_a_warning() {
    let stack = copies(
        MUSIC,
        &[r#"{"": {"event_name": "x"}, "game": {"event_name": "g"}}"#],
    );
    let sounds = stack.music_definitions();
    assert_eq!(sounds.definitions.len(), 1);
    expect_one(
        sounds,
        "music_definitions/no_name",
        Severity::Warning,
        "Cannot define a music definition with no name.",
    );
}

#[test]
fn an_entry_that_is_no_object_is_skipped_and_noted() {
    // The game registers a music with an empty event name, delays 0 and play_in_order false;
    // this crate skips the entry.
    let stack = copies(
        MUSIC,
        &[r#"{"format_version": "1.0.0", "game": {"event_name": "g"}}"#],
    );
    let sounds = stack.music_definitions();
    assert_eq!(sounds.definitions.len(), 1);
    assert!(sounds.get("format_version").is_none());
    let skipped = found(sounds, "core/invalid_value");
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].location.json_path.to_string(), "format_version");
    assert_eq!(skipped[0].severity, Severity::Info);
}

#[test]
fn a_minimum_above_the_maximum_is_kept_with_a_note() {
    let stack = copies(MUSIC, &[r#"{"game": {"min_delay": 9, "max_delay": 3}}"#]);
    let sounds = stack.music_definitions();
    assert_eq!(
        (
            music(sounds, "game").min_delay,
            music(sounds, "game").max_delay
        ),
        (9.0, 3.0)
    );
    expect_one(
        sounds,
        "core/invalid_value",
        Severity::Info,
        "game/min_delay",
    );
}

#[test]
fn equal_bounds_are_fine() {
    expect_clean(
        copies(MUSIC, &[r#"{"game": {"min_delay": 3, "max_delay": 3}}"#]).music_definitions(),
    );
}

#[test]
fn music_members_of_another_type_are_noted_and_an_unknown_member_is_reported() {
    let stack = copies(MUSIC, &[COERCED]);
    let sounds = stack.music_definitions();
    assert_eq!(
        found(sounds, "core/invalid_value").len(),
        3,
        "{:#?}",
        describe(sounds)
    );
    expect_one(
        sounds,
        "core/unrecognized_field",
        Severity::Info,
        "game/odd",
    );
}
