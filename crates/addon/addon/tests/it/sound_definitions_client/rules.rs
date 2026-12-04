//! The findings the content log prints for `sounds/sound_definitions.json`, read out of a stack.

use bedrock_addon::diagnostic::Severity;

use super::common::{
    DEFINITIONS, SUBTITLES, copies, definition, describe, expect_clean, expect_one, found, json,
    latest, pack_of,
};

/// An entry of a `sounds` that is an object is named by its key, as the file has it, not by the
/// index the walk gives it.
#[test]
fn a_finding_of_an_entry_of_a_keyed_sounds_names_the_key() {
    let stack = copies(
        DEFINITIONS,
        &[
            r#"{ "a": { "sounds": { "f": { "name": "s", "volume": "x" }, "b": { "name": "t" } } } }"#,
        ],
    );
    let sounds = stack.sound_definitions_client();
    let paths: Vec<String> = found(sounds, "core/invalid_value")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(paths, ["a/sounds/f/volume"], "{:#?}", describe(sounds));
}

#[test]
fn a_finding_of_an_entry_of_a_listed_sounds_names_the_index() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{ "a": { "sounds": [ { "name": "t" }, { "name": "s", "volume": "x" } ] } }"#],
    );
    let sounds = stack.sound_definitions_client();
    let paths: Vec<String> = found(sounds, "core/invalid_value")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(paths, ["a/sounds/1/volume"], "{:#?}", describe(sounds));
}

#[test]
fn a_category_that_is_no_listed_one_is_noted_and_its_sounds_stay_positional() {
    let stack = copies(DEFINITIONS, &[SUBTITLES]);
    let sounds = stack.sound_definitions_client();
    let music = definition(sounds, "game_music_event");
    assert_eq!(music.category, "ui/music");
    // Not exactly `ui`: positional by default.
    assert!(music.sounds[0].is_3d);
    expect_one(
        sounds,
        "core/invalid_value",
        Severity::Info,
        "game_music_event/category",
    );
    assert_eq!(found(sounds, "core/invalid_value").len(), 1);
}

#[test]
fn every_listed_category_is_accepted() {
    for category in bedrock_addon::families::sound_definitions_client::CATEGORIES {
        let text = latest(&format!(r#"{{"category": "{category}"}}"#));
        expect_clean(copies(DEFINITIONS, &[&text]).sound_definitions_client());
    }
    assert_eq!(
        bedrock_addon::families::sound_definitions_client::CATEGORIES.len(),
        11
    );
}

#[test]
fn an_absent_category_is_no_finding() {
    expect_clean(copies(DEFINITIONS, &[&latest("{}")]).sound_definitions_client());
}

#[test]
fn a_category_that_is_no_string_is_read_as_none_without_a_finding() {
    let stack = copies(DEFINITIONS, &[&latest(r#"{"category": 5}"#)]);
    assert_eq!(
        definition(stack.sound_definitions_client(), "x").category,
        ""
    );
    expect_clean(stack.sound_definitions_client());
}

#[test]
fn a_category_of_another_case_is_noted() {
    let stack = copies(DEFINITIONS, &[&latest(r#"{"category": "Hostile"}"#)]);
    expect_one(
        stack.sound_definitions_client(),
        "core/invalid_value",
        Severity::Info,
        "x/category",
    );
}

#[test]
fn an_external_event_alone_or_with_null_sounds_is_no_finding() {
    for definition in [
        r#"{"external_event_name": "ev"}"#,
        r#"{"external_event_name": "ev", "sounds": null}"#,
        r#"{"external_event_name": null, "sounds": ["a"]}"#,
    ] {
        expect_clean(copies(DEFINITIONS, &[&latest(definition)]).sound_definitions_client());
    }
}

#[test]
fn a_music_name_of_another_category_is_warned() {
    let text = r#"{"format_version": "1.20.20", "sound_definitions": {"music.game.x": {"category": "ambient", "sounds": ["a"]}}}"#;
    let stack = copies(DEFINITIONS, &[text]);
    expect_one(
        stack.sound_definitions_client(),
        "sound_definitions_client/not_music",
        Severity::Warning,
        "The sound category of 'music.game.x' is not set as music in sound_definitions.json",
    );
    assert_eq!(stack.sound_definitions_client().diagnostics().count(), 1);
}

fn named_category(name: &str, category: &str) -> String {
    format!(
        r#"{{"format_version": "1.20.20", "sound_definitions": {{"{name}": {{"category": "{category}"}}}}}}"#
    )
}

/// No `.`: never checked. Another first segment, or another case: not `music`.
#[test]
fn a_music_name_without_a_dot_or_with_another_first_segment_is_never_checked() {
    for (name, category) in [
        ("music", "ambient"),
        ("musical.x", "ambient"),
        ("Music.x", "ambient"),
        ("record.music", "record"),
        ("music.x", "music"),
        ("music.x", "MUSIC"),
    ] {
        let stack = copies(DEFINITIONS, &[&named_category(name, category)]);
        let named: Vec<_> = found(
            stack.sound_definitions_client(),
            "sound_definitions_client/not_music",
        )
        .into_iter()
        .filter(|d| d.to_string().contains("is not set as music"))
        .collect();
        assert!(named.is_empty(), "{name} {category}");
    }
}

#[test]
fn a_music_name_of_the_ui_category_is_checked_like_any_other() {
    let stack = copies(DEFINITIONS, &[&named_category("music.x", "ui")]);
    expect_one(
        stack.sound_definitions_client(),
        "sound_definitions_client/not_music",
        Severity::Warning,
        "is not set as music",
    );
}

/// Vanilla registers an empty sound event under the name; this crate skips it.
#[test]
fn a_definition_that_is_no_object_in_a_1_14_0_file_is_skipped_and_named_twice() {
    let old = r#"{"format_version": "1.14.0", "sound_definitions": {"x": "not an object", "y": {"sounds": ["a"]}}}"#;
    let stack = copies(DEFINITIONS, &[old]);
    let sounds = stack.sound_definitions_client();
    assert!(sounds.get("x").is_none());
    assert!(sounds.get("y").is_some());
    let malformed: Vec<_> = found(sounds, "sound_definitions_client/malformed_sound")
        .into_iter()
        .filter(|d| {
            d.to_string()
                .contains("sound definitions has sound 'x'that is malformed")
        })
        .collect();
    // Once from the step (vanilla's, a kept error) and once from the read of the merged
    // document (this crate's, an information).
    assert_eq!(malformed.len(), 2, "{:#?}", describe(sounds));
    assert!(
        malformed
            .iter()
            .any(|d| d.severity == Severity::Error && d.kept)
    );
    assert!(malformed.iter().any(|d| d.severity == Severity::Info));
}

#[test]
fn a_definition_that_is_no_object_in_a_1_20_20_file_is_skipped_and_named_once() {
    let new = r#"{"format_version": "1.20.20", "sound_definitions": {"x": "not an object", "y": {"sounds": ["a"]}}}"#;
    let stack = copies(DEFINITIONS, &[new]);
    let sounds = stack.sound_definitions_client();
    assert!(sounds.get("x").is_none());
    assert!(sounds.get("y").is_some());
    expect_one(
        sounds,
        "sound_definitions_client/malformed_sound",
        Severity::Info,
        "sound definitions has sound 'x'that is malformed",
    );
}

#[test]
fn an_unknown_member_is_reported_at_every_level() {
    let text = r#"{"format_version": "1.20.20", "stray": 1, "sound_definitions": {"x": {
        "bogus": 1, "sounds": [{"name": "a", "loud": true}],
        "actions": [{"action_type": 1, "other": 2}]}}}"#;
    let stack = copies(DEFINITIONS, &[text]);
    let sounds = stack.sound_definitions_client();
    let paths: Vec<String> = found(sounds, "core/unrecognized_field")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "stray",
            "sound_definitions/x/bogus",
            "sound_definitions/x/sounds/0/loud",
            "sound_definitions/x/actions/0/other"
        ]
    );
    assert!(
        found(sounds, "core/unrecognized_field")
            .iter()
            .all(|d| d.severity == Severity::Info)
    );
    assert_eq!(definition(sounds, "x").extra.get("bogus"), Some(&json("1")));
}

#[test]
fn a_bool_given_as_a_string_is_read_by_the_json_library_and_noted() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(
            r#"{"__use_legacy_max_distance": "false", "sounds": [{"name": "a", "stream": "false"}]}"#,
        )],
    );
    let sounds = stack.sound_definitions_client();
    let x = definition(sounds, "x");
    assert!(x.use_legacy_max_distance);
    assert!(x.sounds[0].stream);
    let paths: Vec<String> = found(sounds, "core/invalid_value")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "sound_definitions/x/__use_legacy_max_distance",
            "sound_definitions/x/sounds/0/stream"
        ]
    );
}

#[test]
fn the_vanilla_spelling_of_the_legacy_flag_and_real_bools_are_no_finding() {
    for definition in [
        r#"{"__use_legacy_max_distance": "true"}"#,
        r#"{"__use_legacy_max_distance": true}"#,
        r#"{"__use_legacy_max_distance": false}"#,
        r#"{"sounds": [{"name": "a", "stream": true, "is3D": false, "interruptible": null}]}"#,
    ] {
        expect_clean(copies(DEFINITIONS, &[&latest(definition)]).sound_definitions_client());
    }
}

#[test]
fn a_bool_given_as_a_number_is_read_by_the_same_rule_and_noted() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(
            r#"{"sounds": [{"name": "a", "is3D": 0, "interruptible": 2}]}"#,
        )],
    );
    let entry = &definition(stack.sound_definitions_client(), "x").sounds[0];
    assert!(!entry.is_3d && entry.interruptible);
    assert_eq!(
        found(stack.sound_definitions_client(), "core/invalid_value").len(),
        2
    );
}

fn bare_paths(pack: usize) -> [(Option<usize>, String); 3] {
    ["b/sounds/0", "b/zz", "n"].map(|path| (Some(pack), path.to_owned()))
}

fn wrapped_paths(pack: usize) -> [(Option<usize>, String); 2] {
    ["sound_definitions/w/sounds/0", "sound_definitions/w/zz"]
        .map(|path| (Some(pack), path.to_owned()))
}

/// `(pack index, 0 = top; path)` of every information of the stack of `texts`, sorted.
fn information_paths_of(texts: &[&str]) -> Vec<(Option<usize>, String)> {
    let stack = copies(DEFINITIONS, texts);
    let mut at: Vec<(Option<usize>, String)> = stack
        .sound_definitions_client()
        .diagnostics()
        .filter(|f| f.severity == Severity::Info)
        .map(|f| (pack_of(f), f.location.json_path.to_string()))
        .collect();
    at.sort();
    at
}

const WRAPPED: &str = r#"{"format_version": "1.14.0", "sound_definitions": {"w": {"category": "neutral", "sounds": [7], "zz": 1}}}"#;
const BARE: &str = r#"{"b": {"category": "neutral", "sounds": [7], "zz": 1}, "n": 5}"#;

/// The path of a finding of a copy is the one its own file has: a copy without the wrapper has
/// its definitions at the root, a copy with it below `sound_definitions`, whatever the layout
/// of the merged document and of the other copies.
#[test]
fn a_finding_of_a_stack_is_at_the_path_of_a_bare_copy_on_top() {
    // The last text is the top pack.
    let mut expected: Vec<_> = bare_paths(0).into_iter().chain(wrapped_paths(1)).collect();
    expected.sort();
    assert_eq!(information_paths_of(&[WRAPPED, BARE]), expected);
}

#[test]
fn a_finding_of_a_stack_is_at_the_path_of_a_wrapped_copy_on_top() {
    let mut expected: Vec<_> = wrapped_paths(0).into_iter().chain(bare_paths(1)).collect();
    expected.sort();
    assert_eq!(information_paths_of(&[BARE, WRAPPED]), expected);
}
