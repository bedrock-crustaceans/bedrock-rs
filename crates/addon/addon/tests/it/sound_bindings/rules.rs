//! The findings the content log prints for `sounds.json`, read out of a stack.

use bedrock_addon::diagnostic::{Kind, Severity};
use bedrock_addon::document::{Merged, RawLayer};
use bedrock_addon::families::sound_bindings::SoundBindings;

use super::common::{
    BINDINGS, Findable, copies, describe, expect_clean, expect_none, expect_one, found, paths_with,
};

const RANGES: &str = r#"{"individual_event_sounds": {"pitch": [0.25, 0.75], "events": {
    "attack": {"sound": "a", "pitch": 0.8},
    "break": {"sound": "a", "pitch": [1.2, 0.8]},
    "burp": {"sound": "a", "pitch": [0.9]},
    "death": {"sound": "a", "pitch": {"min": 0.5}},
    "drink": {"sound": "a", "pitch": true},
    "eat": {"sound": "a", "pitch": []},
    "fall": {"sound": "a", "pitch": {"min": 0.9, "max": 0.1}},
    "fizz": {"sound": "a", "pitch": {"max": 2}},
    "hurt": {"sound": "a", "pitch": [3, 1, 2]},
    "step": {"sound": "a", "pitch": null},
    "thorns": {"sound": "a", "pitch": "[1.5, 0.5]"},
    "swim": {"sound": "a", "pitch": false}
}}}"#;

const NAMED_SOUNDS: &str = r#"{"individual_named_sounds": {"volume": 0.5, "sounds": {
    "a": "x", "b": 5, "c": true, "d": null, "e": ["x"], "f": {"volume": 2}}}}"#;

const LEADS_INTO_CYCLE: &str = r#"{"block_sounds": {
    "a": {"base": "b", "events": {"place": "a.place"}},
    "b": {"base": "a", "events": {"hit": "b.hit"}},
    "tail": {"base": "a"}, "far": {"base": "tail"},
    "0tail": {"base": "a"}, "0far": {"base": "0tail"}}}"#;

const CYCLE_AND_UNKNOWN_BASE: &str = r#"{"block_sounds": {
    "a": {"base": "b"}, "b": {"base": "a", "events": {"hit": "b.hit"}},
    "d": {"base": "nope"}, "self": {"base": "self"}}}"#;

const INTERACTIVE: &str = r#"{"interactive_sounds": {"entity_sounds": {
    "defaults": {"events": {"step": {"default": "x"}}},
    "entities": {"cow": {"events": {"step": {"": "skipped", "stone": {"sound": "y", "volume": 0.5}}, "notanevent": {"default": "z"}}},
                 "bare": {}}}}}"#;

/// A `sounds.json` of entities that break their variants in each way a file can.
fn variants_text() -> String {
    let variant = r#"{"events": {"ambient": "v"}}"#;
    format!(
        r#"{{"entity_sounds": {{"entities": {{
            "no_key": {{"events": {{}}, "variants": {{"map": {{"baby": {variant}}}}}}},
            "no_map": {{"events": {{}}, "variants": {{"key": "'baby'"}}}},
            "empty_map": {{"events": {{}}, "variants": {{"key": "'baby'", "map": {{}}}}}},
            "scalar_map": {{"events": {{}}, "variants": {{"key": "'baby'", "map": 5}}}},
            "empty": {{"events": {{}}, "variants": {{}}}},
            "none": {{"events": {{}}}},
            "fine": {{"events": {{}}, "variants": {{"key": "'baby'", "map": {{"baby": {variant}}}}}}}
        }}}}}}"#
    )
}

/// The names of the unknown events the group reports, from vanilla's text of each: the
/// content-log error of `LevelSoundEventMap::getIdOtherwiseContentError`, after which the file
/// loads, a kept error.
fn unknown_events(sounds: &Merged<SoundBindings, RawLayer>) -> Vec<String> {
    found(sounds, "sound_bindings/not_an_event")
        .iter()
        .filter(|d| d.severity == Severity::Error && d.kept)
        .map(|d| {
            let line = d.code.to_string();
            let name = line
                .strip_prefix("Event name '")
                .and_then(|rest| rest.strip_suffix("' is not a valid LevelSoundEvent"))
                .unwrap_or_else(|| panic!("{line}"));
            assert!(d.detail.is_none());
            name.to_owned()
        })
        .collect()
}

#[test]
fn a_range_given_as_a_bool_is_noted() {
    let stack = copies(BINDINGS, &[RANGES]);
    let sounds = stack.sound_bindings();
    assert_eq!(
        paths_with(sounds, "invalid value"),
        [
            "individual_event_sounds/events/drink/pitch",
            "individual_event_sounds/events/swim/pitch"
        ]
    );
    assert_eq!(sounds.diagnostics().count(), 2, "{:#?}", describe(sounds));
}

#[test]
fn a_named_sound_of_another_type_than_a_name_is_noted() {
    let stack = copies(BINDINGS, &[NAMED_SOUNDS]);
    assert_eq!(
        paths_with(stack.sound_bindings(), "invalid value"),
        [
            "individual_named_sounds/sounds/b",
            "individual_named_sounds/sounds/c",
            "individual_named_sounds/sounds/e"
        ]
    );
}

#[test]
fn an_unknown_event_is_dropped_and_named() {
    let stack = copies(
        BINDINGS,
        &[
            r#"{"individual_event_sounds": {"events": {"notanevent": "x", "break": "y", "undefined": "z"}}}"#,
        ],
    );
    let sounds = stack.sound_bindings();
    // `undefined` names the enum's `Undefined` value, which the binding's lookup refuses with
    // the same line.
    assert_eq!(unknown_events(sounds), ["notanevent", "undefined"]);
    let events = &sounds.individual_event_sounds.events;
    assert_eq!(events.len(), 1);
    assert_eq!(events["break"].sound, "y");
}

/// A member names itself; a type that leads in names the member it enters at.
#[test]
fn every_type_of_a_cycle_and_every_type_leading_into_it_names_the_member_it_enters_at() {
    let stack = copies(BINDINGS, &[LEADS_INTO_CYCLE]);
    let sounds = stack.sound_bindings();
    assert_eq!(
        paths_with(sounds, "Block base sound 'a' is recursively used"),
        [
            "block_sounds/0far/base",
            "block_sounds/0tail/base",
            "block_sounds/a/base",
            "block_sounds/far/base",
            "block_sounds/tail/base"
        ]
    );
    assert_eq!(
        paths_with(sounds, "Block base sound 'b' is recursively used"),
        ["block_sounds/b/base"]
    );
    assert_eq!(sounds.diagnostics().count(), 6);
}

#[test]
fn a_base_cycle_and_an_unknown_base_are_reported_as_kept_errors() {
    let stack = copies(BINDINGS, &[CYCLE_AND_UNKNOWN_BASE]);
    let sounds = stack.sound_bindings();
    assert_eq!(
        paths_with(sounds, "Block base sound 'a' is recursively used"),
        ["block_sounds/a/base"]
    );
    assert_eq!(
        paths_with(sounds, "Block base sound 'b' is recursively used"),
        ["block_sounds/b/base"]
    );
    assert_eq!(
        paths_with(sounds, "Block base sound 'self' is recursively used"),
        ["block_sounds/self/base"]
    );
    assert_eq!(
        paths_with(sounds, "Unknown block base sound 'nope'"),
        ["block_sounds/d/base"]
    );
    assert_eq!(found(sounds, "sound_bindings/recursive_base").len(), 3);
    assert_eq!(found(sounds, "sound_bindings/unknown_base").len(), 1);
    // The two lines are the game's content-log errors, and the file loads: kept.
    assert!(
        sounds
            .diagnostics()
            .all(|d| d.severity == Severity::Error && d.kept)
    );
}

#[test]
fn events_are_required_only_without_a_base() {
    let stack = copies(
        BINDINGS,
        &[
            r#"{"block_sounds": {"based": {"base": "plain"}, "plain": {"events": {}}, "bare": {}},
              "entity_sounds": {"entities": {"pig": {"volume": 1.0}}}}"#,
        ],
    );
    let sounds = stack.sound_bindings();
    assert_eq!(
        paths_with(sounds, "Expected \"events\" object"),
        ["block_sounds/bare", "entity_sounds/entities/pig"]
    );
    assert_eq!(found(sounds, "sound_bindings/expected_events").len(), 2);
    assert!(
        found(sounds, "sound_bindings/expected_events")
            .iter()
            .all(|d| d.severity == Severity::Error && d.kept)
    );
}

#[test]
fn a_section_or_entry_that_is_no_object_asks_for_no_events() {
    let stack = copies(
        BINDINGS,
        &[
            r#"{"individual_event_sounds": 5, "entity_sounds": {"defaults": "x", "entities": {"pig": 3}},
              "block_sounds": {"stone": "x"}}"#,
        ],
    );
    let sounds = stack.sound_bindings();
    assert!(
        sounds
            .findings()
            .iter()
            .all(|d| d.code.kind() != Kind::MissingRequired),
        "no missing required field in {:#?}",
        describe(sounds)
    );
}

#[test]
fn an_object_without_events_is_asked_for_them_in_each_place() {
    let stack = copies(
        BINDINGS,
        &[r#"{"individual_event_sounds": {}, "entity_sounds": {"defaults": {}, "entities": {}}}"#],
    );
    assert_eq!(
        paths_with(stack.sound_bindings(), "Expected \"events\" object"),
        ["individual_event_sounds", "entity_sounds/defaults"]
    );
}

#[test]
fn events_of_another_type_are_as_bad_as_none() {
    let stack = copies(
        BINDINGS,
        &[r#"{"individual_event_sounds": {"events": []}}"#],
    );
    expect_one(
        stack.sound_bindings(),
        "sound_bindings/expected_events",
        Severity::Error,
        "Expected \"events\" object",
    );
}

#[test]
fn named_sounds_without_a_sounds_object_are_an_error() {
    let stack = copies(BINDINGS, &[r#"{"individual_named_sounds": {"volume": 1}}"#]);
    expect_one(
        stack.sound_bindings(),
        "sound_bindings/expected_sounds",
        Severity::Error,
        "Expected \"sounds\" object",
    );
}

#[test]
fn named_sounds_whose_sounds_is_no_object_are_an_error() {
    let stack = copies(
        BINDINGS,
        &[r#"{"individual_named_sounds": {"sounds": "x"}}"#],
    );
    expect_one(
        stack.sound_bindings(),
        "sound_bindings/expected_sounds",
        Severity::Error,
        "Expected \"sounds\" object",
    );
}

#[test]
fn a_missing_section_or_an_empty_sounds_object_asks_for_nothing() {
    for silent in [
        r#"{"individual_named_sounds": 5}"#,
        "{}",
        r#"{"individual_named_sounds": {"sounds": {}}}"#,
    ] {
        expect_none(
            copies(BINDINGS, &[silent]).sound_bindings(),
            "sound_bindings/expected_sounds",
        );
    }
}

#[test]
fn variants_without_a_key_or_map_are_asked_for_them() {
    let stack = copies(BINDINGS, &[&variants_text()]);
    let sounds = stack.sound_bindings();
    assert_eq!(
        paths_with(
            sounds,
            "Expected \"key\" expression for entity with sound variants"
        ),
        ["entity_sounds/entities/no_key/variants"]
    );
    assert_eq!(
        paths_with(
            sounds,
            "Expected \"map\" list for entity with sound variant key"
        ),
        [
            "entity_sounds/entities/empty_map/variants",
            "entity_sounds/entities/no_map/variants",
            "entity_sounds/entities/scalar_map/variants"
        ]
    );
    assert_eq!(
        sounds
            .findings()
            .iter()
            .filter(|d| d.code.kind() == Kind::MissingRequired)
            .count(),
        4,
        "{:#?}",
        describe(sounds)
    );
}

#[test]
fn an_interactive_section_asks_for_no_events() {
    let stack = copies(BINDINGS, &[INTERACTIVE]);
    let sounds = stack.sound_bindings();
    assert!(
        sounds
            .findings()
            .iter()
            .all(|d| d.code.kind() != Kind::MissingRequired),
        "no missing required field in {:#?}",
        describe(sounds)
    );
}

/// The game drops it silently; this crate notes it.
#[test]
fn an_unknown_interactive_event_is_an_information() {
    let stack = copies(BINDINGS, &[INTERACTIVE]);
    let sounds = stack.sound_bindings();
    let unknown = found(sounds, "core/unknown_sound");
    assert_eq!(unknown.len(), 1, "{:#?}", describe(sounds));
    assert_eq!(unknown[0].severity, Severity::Info);
    assert_eq!(sounds.diagnostics().count(), 1, "{:#?}", describe(sounds));
}

#[test]
fn unknown_members_of_the_bindings_are_reported_and_the_known_ones_not() {
    let stack = copies(
        BINDINGS,
        &[r#"{"format_version": "1.0.0", "extra_section": 1,
              "individual_event_sounds": {"events": {"break": {"sound": "a", "loud": 1}}, "odd": 1},
              "interactive_sounds": {"entities": null, "odd": 1}}"#],
    );
    let paths: Vec<String> = found(stack.sound_bindings(), "core/unrecognized_field")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "extra_section",
            "individual_event_sounds/odd",
            "individual_event_sounds/events/break/loud",
            "interactive_sounds/odd"
        ]
    );
}

#[test]
fn the_sounds_member_vanilla_writes_beside_sound_is_known_and_ignored() {
    // bedrock-samples v1.26.50.4 `sounds.json`, `interactive_sounds.block_sounds.amethyst_block`.
    let stack = copies(
        BINDINGS,
        &[
            r#"{"interactive_sounds": {"block_sounds": {"amethyst_block": {"events": {
            "default": "",
            "fall": {"sound": "fall.amethyst_block", "sounds": "fall.amethyst_block", "volume": 0.4},
            "jump": {"sound": "step.amethyst_block", "volume": 1.0}}, "pitch": 1.0, "volume": 1.0}}}}"#,
        ],
    );
    let sounds = stack.sound_bindings();
    expect_clean(sounds);
    let block = &sounds.interactive_sounds.block_sounds["amethyst_block"];
    assert_eq!(block.sounds.events["fall"].sound, "fall.amethyst_block");
    assert_eq!(block.sounds.events["fall"].volume.min, 0.4);
    assert_eq!(block.sounds.events["default"].sound, "");
    assert_eq!(block.sounds.events["jump"].pitch.max, 1.0);
}
