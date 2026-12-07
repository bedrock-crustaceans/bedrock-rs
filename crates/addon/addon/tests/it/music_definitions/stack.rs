//! The music definitions of a pack stack: merging the copies, `replace`, and the copies that
//! cannot be read.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Content;
use bedrock_addon::families::music_definitions::MusicDefinitions;
use bedrock_addon::id::MusicDefinitionId;
use bedrock_addon::load::LoadContext;
use bedrock_addon::storage::PackPath;

use super::common::{
    GAME, MUSIC, copies, describe, expect_clean, expect_one, found, json, music, pack_of,
};

#[test]
fn the_merge_is_field_wise() {
    let stack = copies(MUSIC, &[GAME, r#"{"game": {"min_delay": 10}}"#]);
    let sounds = stack.music_definitions();
    let game = music(sounds, "game");
    assert_eq!(game.event_name, "music.game");
    assert_eq!(
        (game.min_delay_ticks(), game.max_delay_ticks()),
        (200, 3600)
    );
    expect_clean(sounds);
}

#[test]
fn a_definition_belongs_to_the_pack_that_wrote_it_last() {
    let stack = copies(MUSIC, &[GAME, r#"{"game": {"min_delay": 10}}"#]);
    let origin = stack
        .music_definitions()
        .origin(&MusicDefinitionId::parse("game"))
        .unwrap();
    assert_eq!(origin.pack.index(), Some(0));
}

#[test]
fn a_replace_drops_the_definition_below() {
    let stack = copies(
        MUSIC,
        &[GAME, r#"{"game": {"replace": true, "event_name": "x"}}"#],
    );
    let sounds = stack.music_definitions();
    let game = music(sounds, "game");
    assert_eq!(game.event_name, "x");
    assert_eq!((game.min_delay, game.max_delay), (0.0, 0.0));
    assert_eq!(game.replace, Some(json("true")));
    expect_clean(sounds);
}

#[test]
fn a_replace_stays_in_the_merged_json() {
    let stack = copies(
        MUSIC,
        &[GAME, r#"{"game": {"replace": true, "event_name": "x"}}"#],
    );
    assert_eq!(
        *stack.music_definitions().json(),
        json(r#"{"game": {"replace": true, "event_name": "x"}}"#)
    );
}

#[test]
fn a_false_or_absent_replace_merges() {
    for over in [
        r#"{"game": {"replace": false, "event_name": "x"}}"#,
        r#"{"game": {"replace": 0, "event_name": "x"}}"#,
        r#"{"game": {"replace": "", "event_name": "x"}}"#,
        r#"{"game": {"replace": null, "event_name": "x"}}"#,
        r#"{"game": {"event_name": "x"}}"#,
    ] {
        let stack = copies(MUSIC, &[GAME, over]);
        let game = music(stack.music_definitions(), "game");
        assert_eq!(
            (game.event_name.as_str(), game.max_delay),
            ("x", 180.0),
            "{over}"
        );
    }
}

#[test]
fn a_root_replace_drops_every_lower_definition() {
    let stack = copies(
        MUSIC,
        &[
            r#"{"game": {"event_name": "g"}, "end": {"event_name": "e"}}"#,
            r#"{"replace": true, "menu": {"event_name": "m"}}"#,
        ],
    );
    let names: Vec<&str> = stack
        .music_definitions()
        .definitions
        .keys()
        .map(bedrock_addon::id::Id::as_str)
        .collect();
    assert_eq!(names, ["menu"]);
}

#[test]
fn the_root_replace_member_is_no_definition_and_is_noted() {
    let stack = copies(
        MUSIC,
        &[
            r#"{"game": {"event_name": "g"}, "end": {"event_name": "e"}}"#,
            r#"{"replace": true, "menu": {"event_name": "m"}}"#,
        ],
    );
    let sounds = stack.music_definitions();
    let skipped = found(sounds, "core/invalid_value");
    assert_eq!(skipped.len(), 1, "{:#?}", describe(sounds));
    assert_eq!(skipped[0].severity, Severity::Info);
    assert_eq!(skipped[0].location.json_path.to_string(), "replace");
    assert_eq!(pack_of(skipped[0]), Some(0));
}

#[test]
fn a_string_that_is_not_empty_replaces() {
    let stack = copies(
        MUSIC,
        &[GAME, r#"{"game": {"replace": "false", "min_delay": 5}}"#],
    );
    let game = music(stack.music_definitions(), "game");
    assert_eq!(game.event_name, "");
    assert_eq!((game.max_delay, game.min_delay_ticks()), (0.0, 100));
}

#[test]
fn a_replace_given_as_a_string_is_noted_and_so_is_the_delay_the_replaced_definition_lacks() {
    let stack = copies(
        MUSIC,
        &[GAME, r#"{"game": {"replace": "false", "min_delay": 5}}"#],
    );
    let paths: Vec<String> = found(stack.music_definitions(), "core/invalid_value")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    // The string for a bool, and the replaced definition has no `max_delay` left.
    assert_eq!(paths, ["game/replace", "game/min_delay"]);
}

#[test]
fn a_number_replaces_too() {
    let stack = copies(MUSIC, &[GAME, r#"{"game": {"replace": 1}}"#]);
    assert_eq!(music(stack.music_definitions(), "game").max_delay, 0.0);
}

#[test]
fn an_unparsable_music_base_names_its_path() {
    let stack = copies(MUSIC, &["nope", GAME]);
    let sounds = stack.music_definitions();
    assert!(sounds.definitions.is_empty());
    expect_one(
        sounds,
        "core/stack_top_unparsable",
        Severity::Error,
        "Could not parse file at the top of the stack: sounds/music_definitions.json.",
    );
}

#[test]
fn no_file_in_the_stack_is_an_empty_document_without_findings() {
    let stack = copies("textures/readme.txt", &["x"]);
    let sounds = stack.music_definitions();
    expect_clean(sounds);
    assert!(sounds.definitions.is_empty());
}

fn path(text: &str) -> PackPath {
    PackPath::new(text).unwrap()
}

/// What a copy writes merges over a lower pack's copy as the copy it was read from: the client
/// merges the copies as JSON, so a member written that was absent, or an object written as an
/// array, would change the stack.
#[test]
fn a_written_copy_merges_over_a_lower_pack_as_the_copy_it_was_read_from() {
    const LOWER: &str = r#"{"game": {"event_name": "music.game", "min_delay": 60, "max_delay": 180, "override_interruptible": {"a": {"name": "hostile"}}}, "menu": {"event_name": "music.menu", "play_in_order": true}}"#;
    for upper in [
        r#"{"game": {"min_delay": 10}}"#,
        r#"{"game": {"override_interruptible": {"b": {"name": "ui"}}}}"#,
        r#"{"game": {"override_interruptible": [{"name": "ui"}]}}"#,
        r#"{"game": {"min_delay": 0, "play_in_order": false, "event_name": ""}}"#,
        r#"{"menu": {"replace": true, "event_name": "x"}}"#,
        r#"{"game": {"odd": 1, "max_delay": 1e39}, "nether": 5, "": {}}"#,
        "[]",
        "{}",
    ] {
        let cx = LoadContext::detached();
        let written = MusicDefinitions::parse(&path(MUSIC), upper.as_bytes(), &cx)
            .expect("the copy loads")
            .to_json()
            .expect("written");
        let read = copies(MUSIC, &[LOWER, upper]);
        let rewritten = copies(MUSIC, &[LOWER, &written]);
        assert_eq!(
            read.music_definitions().value(),
            rewritten.music_definitions().value(),
            "{upper} written as {written}"
        );
    }
}
