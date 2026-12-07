//! The `format_version` of `sounds/sound_definitions.json` out of a stack: the legacy root, the
//! wrapper, the gates and the engine version.

use bedrock_addon::diagnostic::Severity;

use super::common::{DEFINITIONS, copies, definition, expect_clean, expect_none, expect_one};

#[test]
fn a_wrapper_without_a_version_is_read_as_a_legacy_root() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{ "sound_definitions": { "x": { "sounds": ["a"] } } }"#],
    );
    let sounds = stack.sound_definitions_client();
    assert!(sounds.get("x").is_none());
    let lost = definition(sounds, "sound_definitions");
    assert!(lost.sounds.is_empty() && lost.use_legacy_max_distance);
    assert_eq!(sounds.sound_definitions.len(), 1);
    expect_one(
        sounds,
        "core/sound_definitions_wrapper_without_version",
        Severity::Info,
        "",
    );
}

#[test]
fn an_unparsable_version_reads_the_wrapper_as_a_definition() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{ "format_version": "banana", "sound_definitions": { "x": { "sounds": ["a"] } } }"#],
    );
    let sounds = stack.sound_definitions_client();
    assert!(sounds.get("x").is_none());
    assert!(sounds.get("sound_definitions").is_some());
    expect_one(
        sounds,
        "core/sound_definitions_wrapper_without_version",
        Severity::Info,
        "",
    );
}

#[test]
fn an_unparsable_version_reads_the_version_member_as_a_definition() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{ "format_version": "banana", "sound_definitions": { "x": { "sounds": ["a"] } } }"#],
    );
    assert!(
        stack
            .sound_definitions_client()
            .get("format_version")
            .is_some()
    );
}

#[test]
fn a_wrapper_with_a_1_14_0_version_is_a_wrapper() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{ "format_version": "1.14.0", "sound_definitions": { "x": { "sounds": ["a"] } } }"#],
    );
    let sounds = stack.sound_definitions_client();
    assert!(sounds.get("x").is_some());
    expect_none(sounds, "core/sound_definitions_wrapper_without_version");
}

#[test]
fn a_future_version_is_read_as_the_newest_shape_and_noted() {
    // The game has no ceiling and says nothing; this crate adds an information.
    let stack = copies(
        DEFINITIONS,
        &[
            r#"{"format_version": "9.0.0", "sound_definitions": {"x": {"max_distance": 4, "sounds": ["a"]}}}"#,
        ],
    );
    let sounds = stack.sound_definitions_client();
    assert_eq!(definition(sounds, "x").max_distance, 4.0);
    expect_one(
        sounds,
        "core/format_version_above_engine",
        Severity::Info,
        "9.0.0",
    );
    assert_eq!(sounds.diagnostics().count(), 1);
}

#[test]
fn the_engine_version_is_not_above_the_engine() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{"format_version": "1.26.60", "sound_definitions": {}}"#],
    );
    expect_clean(stack.sound_definitions_client());
}

#[test]
fn a_version_just_above_the_engine_is_noted() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{"format_version": "1.26.71", "sound_definitions": {}}"#],
    );
    expect_one(
        stack.sound_definitions_client(),
        "core/format_version_above_engine",
        Severity::Info,
        "1.26.71",
    );
}

#[test]
fn a_version_given_as_three_integers_is_read_as_a_version() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{"format_version": [1, 20, 20], "sound_definitions": {"x": {"max_distance": 16}}}"#],
    );
    assert_eq!(
        definition(stack.sound_definitions_client(), "x").max_distance,
        16.0
    );
    expect_clean(stack.sound_definitions_client());
}

#[test]
fn a_version_given_as_two_integers_is_no_version() {
    let stack = copies(
        DEFINITIONS,
        &[r#"{"format_version": [1, 20], "x": {"max_distance": 16}}"#],
    );
    let x = definition(stack.sound_definitions_client(), "x");
    assert_eq!(x.max_distance, 0.0);
    assert!(x.use_legacy_max_distance);
}
