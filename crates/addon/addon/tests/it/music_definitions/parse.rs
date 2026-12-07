//! Reading `sounds/music_definitions.json` out of a stack: the delays, the override list and the
//! members of another type.

use super::common::{GAME, MUSIC, copies, expect_clean, music};

const COERCED: &str = r#"{"game": {"event_name": 5, "min_delay": "1", "max_delay": null, "play_in_order": "no", "odd": 1}}"#;

#[test]
fn delays_are_stored_as_ticks() {
    let stack = copies(MUSIC, &[GAME]);
    let game = music(stack.music_definitions(), "game");
    assert_eq!((game.min_delay, game.max_delay), (60.0, 180.0));
    assert_eq!(
        (game.min_delay_ticks(), game.max_delay_ticks()),
        (1200, 3600)
    );
    assert!(!game.play_in_order);
    expect_clean(stack.music_definitions());
}

#[test]
fn ticks_are_truncated_not_rounded() {
    let stack = copies(
        MUSIC,
        &[r#"{"game": {"min_delay": 0.99, "max_delay": 1.07}}"#],
    );
    let game = music(stack.music_definitions(), "game");
    assert_eq!((game.min_delay_ticks(), game.max_delay_ticks()), (19, 21));
}

#[test]
fn override_interruptible_entries_are_read_by_name_and_an_unnamed_one_is_empty() {
    let stack = copies(
        MUSIC,
        &[
            r#"{"game": {"play_in_order": true, "override_interruptible": [{"name": "record"}, "bare", {"other": 1}]}}"#,
        ],
    );
    let sounds = stack.music_definitions();
    let game = music(sounds, "game");
    assert!(game.play_in_order);
    // An entry that is no object, or has no name, is `""`.
    assert_eq!(game.override_interruptible, ["record", "", ""]);
    expect_clean(sounds);
}

#[test]
fn music_members_of_another_type_are_coerced_as_the_fork_does() {
    let stack = copies(MUSIC, &[COERCED]);
    let game = music(stack.music_definitions(), "game");
    assert_eq!(game.event_name, "");
    assert_eq!((game.min_delay, game.max_delay), (0.0, 0.0));
    assert!(game.play_in_order);
}
