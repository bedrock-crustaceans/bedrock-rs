//! Reading `sounds/sound_definitions.json` out of a stack: the members, their defaults and
//! coercions, and what is dropped or refused.

use bedrock_addon::diagnostic::{Kind, Severity};
use bedrock_addon::families::sound_definitions_client::SoundEntryForm;

use super::common::{
    DEFINITIONS, SUBTITLES, copies, definition, describe, expect_clean, expect_one, found, latest,
};

const COERCIONS: &str = r#"{"format_version": "1.20.20", "sound_definitions": {
    "x": {"sounds": [{"name": "a", "weight": 2.9}, {"name": "b", "weight": "2"}, {"name": 5}]},
    "y": {"external_event_name": 7, "sounds": ["c"]}}}"#;

/// The two JSON strings embedded in the game as its functional-test inputs.
#[test]
fn subtitles_are_read_as_written() {
    let stack = copies(DEFINITIONS, &[SUBTITLES]);
    let sounds = stack.sound_definitions_client();
    assert_eq!(definition(sounds, "subtitle_sound").subtitle, "a subtitle");
    assert_eq!(definition(sounds, "no_subtitle_sound").subtitle, "");
    assert_eq!(
        definition(sounds, "special_chars_subtitle_sound").subtitle,
        "!@#$%^&*()_+-=[]{};':,./<>?\u{e9}"
    );
}

#[test]
fn a_definition_with_an_external_event_reads_no_sounds_and_is_noted() {
    let text = latest(
        r#"{"external_event_name": "ev", "external_event_parameters": [{"parameter": "p", "value": 1.5}, {"parameter": "q", "value": 1}], "sounds": ["a"]}"#,
    );
    let stack = copies(DEFINITIONS, &[&text]);
    let sounds = stack.sound_definitions_client();
    let x = definition(sounds, "x");
    assert_eq!(x.external_event_name.as_deref(), Some("ev"));
    assert!(x.sounds.is_empty());
    let parameters: Vec<(&str, f32)> = x
        .external_event_parameters
        .iter()
        .map(|p| (p.parameter.as_str(), p.value))
        .collect();
    // An integer value is not a double: 0.0.
    assert_eq!(parameters, [("p", 1.5), ("q", 0.0)]);
    // The game's error for this is gone from 1.26.60: an information of ours at the definition
    let at_x: Vec<_> = found(sounds, "core/invalid_value")
        .into_iter()
        .filter(|d| {
            d.severity == Severity::Info && d.location.json_path.to_string().ends_with("/x")
        })
        .collect();
    assert_eq!(at_x.len(), 1, "{:#?}", describe(sounds));
}

#[test]
fn an_entry_takes_the_defaults_of_its_form() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(
            r#"{"category": "music", "sounds": ["s", {"name": "a"}]}"#,
        )],
    );
    let sounds = stack.sound_definitions_client();
    let x = definition(sounds, "x");
    let (path, object) = (&x.sounds[0], &x.sounds[1]);
    assert_eq!(path.form, SoundEntryForm::Path);
    assert_eq!(object.form, SoundEntryForm::Object);
    assert!(!path.interruptible && object.interruptible);
    assert!(!path.is_3d && !object.is_3d);
    for entry in [path, object] {
        assert_eq!((entry.weight, entry.volume, entry.pitch), (1, 1.0, 1.0));
        assert!(!entry.stream);
    }
    expect_clean(sounds);
}

#[test]
fn is_3d_defaults_to_false_for_music_and_ui_in_any_case_only() {
    for (category, expected) in [
        ("music", false),
        ("MUSIC", false),
        ("ui", false),
        ("Ui", false),
        ("hostile", true),
        ("ui/music", true),
    ] {
        let text = latest(&format!(r#"{{"category": "{category}", "sounds": ["s"]}}"#));
        let stack = copies(DEFINITIONS, &[&text]);
        assert_eq!(
            definition(stack.sound_definitions_client(), "x").sounds[0].is_3d,
            expected,
            "{category}"
        );
    }
}

#[test]
fn is_3d_defaults_to_true_without_a_category_and_reads_as_written() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(
            r#"{"sounds": ["s", {"name": "a", "is3D": false}]}"#,
        )],
    );
    let x = definition(stack.sound_definitions_client(), "x");
    assert!(x.sounds[0].is_3d && !x.sounds[1].is_3d);
}

#[test]
fn the_members_the_game_ignores_are_known_and_kept_as_extra() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(
            r#"{"volume": 1, "pitch": 1, "sounds": [{"name": "a", "load_on_low_memory": true, "pitch:": 1.0}]}"#,
        )],
    );
    let sounds = stack.sound_definitions_client();
    expect_clean(sounds);
    let x = definition(sounds, "x");
    assert!(x.extra.get("volume").is_some());
    assert!(x.sounds[0].extra.get("pitch:").is_some());
    assert!(x.sounds[0].extra.get("load_on_low_memory").is_some());
    // `allow_concurrent_streaming` is read from 1.26.60 on: the
    // `streaming` tests.
}

#[test]
fn weights_and_names_of_another_type_are_coerced() {
    let stack = copies(DEFINITIONS, &[COERCIONS]);
    let x = definition(stack.sound_definitions_client(), "x");
    let read: Vec<(&str, i32)> = x
        .sounds
        .iter()
        .map(|s| (s.name.as_str(), s.weight))
        .collect();
    assert_eq!(read, [("a", 2), ("b", 0), ("", 1)]);
}

#[test]
fn an_external_event_name_that_is_a_number_is_dropped_and_noted_at_the_definition() {
    let stack = copies(DEFINITIONS, &[COERCIONS]);
    let sounds = stack.sound_definitions_client();
    let y = definition(sounds, "y");
    assert_eq!(y.external_event_name, None);
    assert_eq!(y.sounds[0].name, "c");
    let at_y = found(sounds, "core/invalid_value")
        .iter()
        .filter(|d| d.location.json_path.to_string() == "sound_definitions/y")
        .count();
    assert_eq!(at_y, 1);
}

#[test]
fn a_weight_and_a_name_of_another_type_are_noted_at_their_members() {
    let stack = copies(DEFINITIONS, &[COERCIONS]);
    let warned: Vec<String> = found(stack.sound_definitions_client(), "core/invalid_value")
        .iter()
        .filter(|d| {
            d.severity == Severity::Info
                && d.location.json_path.to_string() != "sound_definitions/y"
        })
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        warned,
        [
            "sound_definitions/x/sounds/0/weight",
            "sound_definitions/x/sounds/1/weight",
            "sound_definitions/x/sounds/2/name"
        ]
    );
}

#[test]
fn a_float_member_of_another_type_reads_as_zero_with_a_warning() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(
            r#"{"min_distance": "4", "max_distance": [4], "sounds": [{"name": "a", "volume": {"v": 1}, "pitch": true}]}"#,
        )],
    );
    let sounds = stack.sound_definitions_client();
    let x = definition(sounds, "x");
    assert_eq!((x.min_distance, x.max_distance), (0.0, 0.0));
    // A bool is 0.0 or 1.0 and, not being one of the three types the reader notes, no finding.
    assert_eq!((x.sounds[0].volume, x.sounds[0].pitch), (0.0, 1.0));
    assert_eq!(
        found(sounds, "core/invalid_value").len(),
        3,
        "{:#?}",
        describe(sounds)
    );
}

#[test]
fn entries_of_another_type_are_skipped_and_null_silently() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(r#"{"sounds": [null, 5, true, ["a"], "kept"]}"#)],
    );
    let sounds = stack.sound_definitions_client();
    let x = definition(sounds, "x");
    assert_eq!(x.sounds.len(), 1);
    assert_eq!(x.sounds[0].name, "kept");
    let paths: Vec<String> = found(sounds, "core/invalid_value")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "sound_definitions/x/sounds/1",
            "sound_definitions/x/sounds/2",
            "sound_definitions/x/sounds/3"
        ]
    );
}

#[test]
fn a_sound_path_of_1024_bytes_is_dropped_with_a_note() {
    let long = "a".repeat(1024);
    let stack = copies(
        DEFINITIONS,
        &[&latest(&format!(
            r#"{{"sounds": ["{long}", {{"name": "{long}"}}]}}"#
        ))],
    );
    let sounds = stack.sound_definitions_client();
    assert!(definition(sounds, "x").sounds.is_empty());
    let errors: Vec<_> = found(sounds, "core/invalid_value")
        .into_iter()
        .filter(|d| d.severity == Severity::Info)
        .collect();
    assert_eq!(errors.len(), 2);
}

#[test]
fn a_sound_path_of_1023_bytes_is_kept() {
    let fits = "a".repeat(1023);
    let stack = copies(
        DEFINITIONS,
        &[&latest(&format!(r#"{{"sounds": ["{fits}"]}}"#))],
    );
    assert_eq!(
        definition(stack.sound_definitions_client(), "x")
            .sounds
            .len(),
        1
    );
    assert!(
        stack
            .sound_definitions_client()
            .diagnostics()
            .all(|d| d.code.kind() != Kind::InvalidValue),
        "no invalid value in {:#?}",
        describe(stack.sound_definitions_client())
    );
}

#[test]
fn actions_are_read_with_the_integer_and_double_tests() {
    let stack = copies(
        DEFINITIONS,
        &[&latest(
            r#"{"actions": ["skipped", {"action_type": 3, "name": "n", "target": "t", "enabled": true, "param": 1.5, "delay": 2},
                {"action_type": 3.0}]}"#,
        )],
    );
    let sounds = stack.sound_definitions_client();
    let actions = &definition(sounds, "x").actions;
    assert_eq!(actions.len(), 2);
    let first = &actions[0];
    assert_eq!(
        (
            first.action_type,
            first.name.as_str(),
            first.target.as_str()
        ),
        (3, "n", "t")
    );
    // `delay` is an integer, not a double: 0.0.
    assert_eq!((first.enabled, first.param, first.delay), (true, 1.5, 0.0));
    // A real `action_type` is not an integer: −1.
    assert_eq!(actions[1].action_type, -1);
    assert!(!actions[1].enabled);
    expect_clean(sounds);
}

#[test]
fn a_root_that_is_an_array_loads_nothing_and_is_malformed() {
    let stack = copies(DEFINITIONS, &["[1, 2]"]);
    let sounds = stack.sound_definitions_client();
    assert!(sounds.sound_definitions.is_empty());
    expect_one(
        sounds,
        "sound_definitions_client/contents_malformed",
        Severity::Error,
        "sound_definitions.json contents is malformed",
    );
}

#[test]
fn a_null_root_loads_nothing_silently() {
    let stack = copies(DEFINITIONS, &["null"]);
    expect_clean(stack.sound_definitions_client());
    assert!(
        stack
            .sound_definitions_client()
            .sound_definitions
            .is_empty()
    );
}
