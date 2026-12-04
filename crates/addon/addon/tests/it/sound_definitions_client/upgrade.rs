//! An older `sounds/sound_definitions.json` upgraded to the newest shape in a stack.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::version::SemVersion;

use super::common::{
    DEFINITIONS, copies, definition, describe, expect_clean, expect_one, found, json, latest,
};

const PIG_LEGACY: &str = r#"{ "mob.pig.say": { "category": "neutral", "max_distance": 16, "sounds": [ { "name": "a", "pitch": 1.2, "volume": 0.5 } ] } }"#;

const INTEGER_DISTANCES: &str = r#"{"format_version": "1.14.0", "sound_definitions": {"x": {"min_distance": 2, "max_distance": 32.0, "sounds": []}}}"#;

const LEGACY_WITH_VERSION: &str = r#"{ "format_version": "1.10.0", "a": { "sounds": ["x"] } }"#;

#[test]
fn a_legacy_root_upgrades_to_the_1_26_50_document() {
    let stack = copies(DEFINITIONS, &[PIG_LEGACY]);
    let sounds = stack.sound_definitions_client();
    assert_eq!(
        *sounds.json(),
        json(
            r#"{ "format_version": "1.26.50", "sound_definitions": { "mob.pig.say": { "category": "neutral", "__use_legacy_max_distance": "true", "max_distance": 0.0, "min_distance": null, "sounds": [ { "name": "a", "volume": 0.5 } ] } } }"#
        )
    );
    assert_eq!(sounds.format_version, Some(SemVersion::new(1, 26, 50)));
}

#[test]
fn a_legacy_definition_reads_with_the_legacy_distance_and_no_entry_pitch() {
    let stack = copies(DEFINITIONS, &[PIG_LEGACY]);
    let pig = definition(stack.sound_definitions_client(), "mob.pig.say");
    assert!(pig.use_legacy_max_distance);
    assert_eq!(pig.max_distance, 0.0);
    assert_eq!((pig.sounds[0].pitch, pig.sounds[0].volume), (1.0, 0.5));
}

/// The entry's `pitch` the 1.14.0 step removes ("no message") is noted at the member as the
/// file has it.
#[test]
fn a_legacy_root_reports_the_distance_and_the_entry_pitch_it_drops() {
    let stack = copies(DEFINITIONS, &[PIG_LEGACY]);
    let sounds = stack.sound_definitions_client();
    expect_one(sounds, "core/dropped_field", Severity::Info, "max_distance");
    let dropped: Vec<String> = sounds
        .diagnostics()
        .filter(|d| d.code.id() == "core/dropped_field" && d.severity == Severity::Info)
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        dropped,
        ["mob.pig.say/max_distance", "mob.pig.say/sounds/0/pitch"],
        "{:#?}",
        describe(sounds)
    );
    assert_eq!(sounds.diagnostics().count(), 2, "{:#?}", describe(sounds));
}

/// The 1.14.0 step sets every definition's
/// `__use_legacy_max_distance` to `"true"`, as the game's does; a value of the file's under
/// that name that is another one is noted at the member, and `"true"` says nothing.
#[test]
fn a_legacy_distance_flag_of_the_file_the_1_14_step_writes_over_is_noted() {
    let stack = copies(
        DEFINITIONS,
        &[
            r#"{ "a": { "__use_legacy_max_distance": "false", "sounds": [ "s" ] }, "b": { "__use_legacy_max_distance": 7, "sounds": [ "t" ] }, "c": { "__use_legacy_max_distance": "true", "sounds": [ "u" ] }, "d": { "sounds": [ "v" ] } }"#,
        ],
    );
    let sounds = stack.sound_definitions_client();
    let dropped: Vec<String> = sounds
        .diagnostics()
        .filter(|d| d.code.id() == "core/dropped_field" && d.severity == Severity::Info)
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        dropped,
        ["a/__use_legacy_max_distance", "b/__use_legacy_max_distance"],
        "the flag the step writes over is not told: {:#?}",
        describe(sounds)
    );
    assert_eq!(sounds.diagnostics().count(), 2, "{:#?}", describe(sounds));
    for name in ["a", "b", "c", "d"] {
        assert!(definition(sounds, name).use_legacy_max_distance, "{name}");
    }
}

#[test]
fn the_1_14_0_step_zeroes_integer_distances_only() {
    let stack = copies(DEFINITIONS, &[INTEGER_DISTANCES]);
    let sounds = stack.sound_definitions_client();
    assert_eq!(
        *sounds.json(),
        json(
            r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"min_distance": 0.0, "max_distance": 32.0, "sounds": []}}}"#
        )
    );
    let x = definition(sounds, "x");
    assert_eq!((x.min_distance, x.max_distance), (0.0, 32.0));
    assert!(!x.use_legacy_max_distance);
}

#[test]
fn a_zeroed_integer_distance_is_noted_once() {
    let stack = copies(DEFINITIONS, &[INTEGER_DISTANCES]);
    let sounds = stack.sound_definitions_client();
    expect_one(sounds, "core/dropped_field", Severity::Info, "min_distance");
    assert_eq!(found(sounds, "core/dropped_field").len(), 1);
}

#[test]
fn a_1_20_20_file_reads_integer_distances() {
    let text = latest(r#"{"min_distance": 2, "max_distance": 32}"#);
    let stack = copies(DEFINITIONS, &[&text]);
    let sounds = stack.sound_definitions_client();
    // Only the 1.26.50 step runs: the stamp, and no entry streams.
    assert_eq!(*sounds.json(), json(&text.replace("1.20.20", "1.26.50")));
    let x = definition(sounds, "x");
    assert_eq!((x.min_distance, x.max_distance), (2.0, 32.0));
    expect_clean(sounds);
}

#[test]
fn the_1_26_50_step_turns_off_concurrent_streaming_of_an_older_streamed_entry() {
    let stack = copies(
        DEFINITIONS,
        &[
            r#"{ "format_version": "1.20.20", "sound_definitions": { "music.x": { "category": "music",
  "sounds": [ { "name": "sounds/music/x", "stream": true }, "sounds/music/y" ] } } }"#,
        ],
    );
    let sounds = stack.sound_definitions_client();
    assert_eq!(
        *sounds.json(),
        json(
            r#"{ "format_version": "1.26.50", "sound_definitions": { "music.x": { "category": "music",
  "sounds": [ { "name": "sounds/music/x", "stream": true, "allow_concurrent_streaming": false }, "sounds/music/y" ] } } }"#
        ),
        "{:#?}",
        describe(sounds)
    );
    assert_eq!(sounds.format_version, Some(SemVersion::new(1, 26, 50)));
    // The step says nothing ("no message is logged").
    expect_clean(sounds);
}

#[test]
fn a_legacy_root_version_member_becomes_a_definition_in_the_merged_json() {
    let stack = copies(DEFINITIONS, &[LEGACY_WITH_VERSION]);
    let sounds = stack.sound_definitions_client();
    let merged = sounds.json().as_object().unwrap();
    assert_eq!(
        merged
            .get("sound_definitions")
            .unwrap()
            .as_object()
            .unwrap()
            .get("format_version"),
        Some(&json(
            r#"{ "__use_legacy_max_distance": "true", "sounds": null, "max_distance": null, "min_distance": null }"#
        ))
    );
    assert_eq!(definition(sounds, "a").sounds[0].name, "x");
    assert!(sounds.get("format_version").is_some());
}

/// At the member as the file has it, at the root: the file has no wrapper.
#[test]
fn a_legacy_root_version_member_is_noted_at_the_root() {
    let stack = copies(DEFINITIONS, &[LEGACY_WITH_VERSION]);
    let sounds = stack.sound_definitions_client();
    expect_one(
        sounds,
        "core/invalid_value",
        Severity::Info,
        "| format_version |",
    );
    assert_eq!(sounds.diagnostics().count(), 1, "{:#?}", describe(sounds));
}
