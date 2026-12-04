//! The events: the legacy event reader's lines, what it leaves out, and its Molang.

use crate::common::{
    LEGACY, at, dropped, effect_with, findings, found, json, legacy_loaded_and_written, loaded,
    notes_of_what_is_left_out, number, object,
};

const AT: &str = "particle_effect/events";

/// A legacy document of `events`.
fn legacy_events(entries: &str) -> String {
    effect_with(LEGACY, &format!(r#""events": {entries}"#))
}

/// The legacy event sections that log a line, each with the line.
fn legacy_event_cases(at: &str) -> Vec<(&'static str, String)> {
    vec![
        (
            r#"{"": {}}"#,
            format!(
                "{at}/ particle/event_without_name: Attempting to extract an event with an empty name!"
            ),
        ),
        (
            r#"{"e": 1}"#,
            format!("{at}/e particle/event_no_data: Particle effect event has no valid data!"),
        ),
        (
            r#"{"e": {"sequence": 1}}"#,
            format!("{at}/e/sequence particle/sequence: Error reading sequence field!"),
        ),
        (
            r#"{"e": {"randomize": 1}}"#,
            format!("{at}/e/randomize particle/random: Error reading random field!"),
        ),
        (
            r#"{"e": {"randomize": [{"weight": "x"}]}}"#,
            format!(
                "{at}/e/randomize/0/weight particle/weight: Error reading weight field!  Ignoring random option"
            ),
        ),
        (
            r#"{"e": {"randomize": [{"weight": -0.5}]}}"#,
            format!(
                "{at}/e/randomize/0/weight particle/weight_negative: Weight field must be zero or greater.  Ignoring random option"
            ),
        ),
        (
            r#"{"e": {"particle_effect": 1}}"#,
            format!(
                "{at}/e/particle_effect particle/effect_section: particle_effect section is invalid"
            ),
        ),
        (
            r#"{"e": {"particle_effect": {"type": "emitter"}}}"#,
            format!("{at}/e/particle_effect/effect particle/effect_missing: Effect field missing!"),
        ),
        (
            r#"{"e": {"particle_effect": {"effect": "x"}}}"#,
            format!("{at}/e/particle_effect/type particle/type_missing: Type field missing!"),
        ),
        (
            r#"{"e": {"particle_effect": {"effect": "x", "type": "none"}}}"#,
            format!("{at}/e/particle_effect/type particle/type_missing: Type field missing!"),
        ),
        (
            r#"{"e": {"sound_effect": 1}}"#,
            format!(
                "{at}/e/sound_effect particle/sound_section: sound_effect section should be an object"
            ),
        ),
        (
            r#"{"e": {"sound_effect": {"event_name": 1}}}"#,
            format!(
                "{at}/e/sound_effect/event_name particle/sound_name: sound_effect.event_name should be a string"
            ),
        ),
    ]
}

#[test]
fn a_legacy_events_member_that_is_no_object_is_told() {
    assert_eq!(
        found(&legacy_events("[]")),
        [format!(
            "Error {AT} particle/no_events: No events found in events section!"
        )]
    );
}

/// The legacy event reader's line for each part of an event it leaves out; a section that is
/// an object, and a random option skipped for its weight, go whole, noted where they are.
#[test]
fn the_legacy_event_reader_tells_each_part_it_leaves_out() {
    for (entries, expected) in legacy_event_cases(AT) {
        let effect = loaded(&legacy_events(entries));
        let mut lines = vec![format!("Error {expected}")];
        for section in ["particle_effect", "sound_effect"] {
            if entries.contains(&format!(r#""{section}": {{"#)) {
                lines.push(format!(
                    "Info {AT}/e/{section} core/dropped_field: field dropped"
                ));
            }
        }
        if entries.contains(r#""randomize": [{"#) {
            lines.push(format!(
                "Info {AT}/e/randomize/0 core/dropped_field: field dropped"
            ));
        }
        assert_eq!(findings(effect.diagnostics()), lines, "{entries}");
        let node = effect.events.as_ref().unwrap().get("e");
        assert!(
            node.is_none_or(|node| node.particle_effect.is_none() && node.sound_effect.is_none()),
            "{entries}"
        );
        assert!(
            node.is_none_or(|node| node.randomize.as_ref().is_none_or(Vec::is_empty)),
            "{entries}"
        );
    }
}

/// A random option of weight exactly 0 is an option.
#[test]
fn a_legacy_random_option_of_weight_0_is_an_option() {
    let zero = loaded(&legacy_events(
        r#"{"e": {"randomize": [{"weight": 0, "log": "a"}, {"weight": 2, "log": "b"}]}}"#,
    ));
    assert_eq!(findings(zero.diagnostics()), [] as [&str; 0]);
    assert_eq!(
        zero.events.as_ref().unwrap()["e"]
            .randomize
            .as_ref()
            .unwrap()
            .len(),
        2
    );
}

/// A legacy random option without a weight is left out with the game's line; it goes with its
/// `log`, noted.
#[test]
fn a_legacy_random_option_without_a_weight_is_left_out() {
    let legacy = loaded(&effect_with(
        LEGACY,
        r#""events": {"e": {"randomize": [{"log": "x"}]}}"#,
    ));
    assert_eq!(
        findings(legacy.diagnostics()),
        [
            "Error particle_effect/events/e/randomize/0/weight particle/weight: Error reading weight field!  Ignoring random option",
            "Info particle_effect/events/e/randomize/0 core/dropped_field: field dropped",
        ]
    );
    let node = &legacy.events.as_ref().unwrap()["e"];
    assert_eq!(node.randomize.as_ref().map(Vec::len), Some(0));
}

/// A random option skipped for its `weight` goes with every member it has, noted where it is.
#[test]
fn a_random_option_that_goes_whole_for_its_weight_is_noted_where_it_is() {
    let options = r#""events": {"e": {"randomize": [{"expression": "v.a = 1;"}, {"weight": -1, "expression": "v.b = 2;", "log": "x"}, {"weight": "w", "log": "y"}, {"weight": 1, "expression": "v.c = 3;"}]}}"#;
    assert_eq!(
        dropped(&effect_with(LEGACY, options)),
        [
            "Info particle_effect/events/e/randomize/0",
            "Info particle_effect/events/e/randomize/1",
            "Info particle_effect/events/e/randomize/2",
        ],
        "a random option that is skipped is not told at the option"
    );
}

/// The legacy parser reads an event's Molang only from a string; a number is nothing, without
/// a line of the game's, and the upgrade gives the node its 0. We note it where it is.
#[test]
fn a_legacy_event_s_molang_that_is_no_string_is_0_with_a_note() {
    let silent = loaded(&legacy_events(
        r#"{"e": {"expression": 5, "particle_effect": {"effect": "x", "type": "emitter", "pre_effect_expression": 7}}}"#,
    ));
    assert_eq!(
        findings(silent.diagnostics()),
        [
            format!("Info {AT}/e/expression core/invalid_type: wrong JSON type"),
            format!(
                "Info {AT}/e/particle_effect/pre_effect_expression core/invalid_type: wrong JSON type"
            ),
        ]
    );
    let node = &silent.events.as_ref().unwrap()["e"];
    assert_eq!(node.expression, Some(number(0.0)));
    assert_eq!(
        node.particle_effect.as_ref().unwrap().pre_effect_expression,
        Some(number(0.0))
    );
}

#[test]
fn a_legacy_event_s_molang_string_is_an_expression_at_version_13() {
    let text = loaded(&legacy_events(
        r#"{"e": {"expression": "variable.a = 1;"}}"#,
    ));
    assert_eq!(
        text.events.as_ref().unwrap()["e"].expression,
        Some(object("variable.a = 1;", 13))
    );
}

/// An event's `particle_effect` or `sound_effect` without its required strings goes whole,
/// and its Molang that is no string is read as nothing; each is noted where it is.
#[test]
fn an_event_section_the_legacy_parser_leaves_out_is_noted_where_it_is() {
    let events = effect_with(
        LEGACY,
        r#""events": {"e": {"expression": [7], "particle_effect": {"effect": "demo:other", "type": 7, "pre_effect_expression": 7}, "sound_effect": {"event_name": 7, "zz": 1}}, "f": {"expression": "v.x = 1;", "particle_effect": {"effect": "demo:other", "type": "emitter"}}}"#,
    );
    assert_eq!(
        notes_of_what_is_left_out(&events),
        [
            "core/invalid_type particle_effect/events/e/expression",
            "core/invalid_type particle_effect/events/e/particle_effect/pre_effect_expression",
            "core/dropped_field particle_effect/events/e/particle_effect",
            "core/dropped_field particle_effect/events/e/sound_effect",
        ]
    );
}

/// A legacy effect whose event `e` is the `sequence` of these elements, loaded and written.
fn legacy_sequence(sequence: &str) -> (Vec<String>, String) {
    legacy_loaded_and_written(
        r#""minecraft:emitter_rate_instant":{"num_particles":1},"minecraft:emitter_lifetime_once":{"active_time":1}"#,
        &format!(r#","events":{{"e":{{"sequence":[{sequence}]}}}}"#),
    )
}

/// An element of a legacy `sequence` that is no object is left out, told at the element with
/// the legacy reader's content-log line, a kept error.
#[test]
fn a_legacy_particle_sequence_element_that_is_no_object_is_told_at_the_element() {
    let (found, written) = legacy_sequence(r#"{"expression":"v.a = 1;"},7"#);
    assert_eq!(
        found,
        ["particle/event_no_data Error at particle_effect/events/e/sequence/1"]
    );
    let written_sequence = at(&json(&written), "particle_effect/events/e/sequence")
        .and_then(|list| list.as_array().map(Vec::len));
    assert_eq!(written_sequence, Some(1), "{written}");
}

/// An element of a legacy `sequence` with a `randomize` of no options is kept as written.
#[test]
fn a_legacy_particle_sequence_element_with_an_empty_randomize_is_kept() {
    let (found, written) = legacy_sequence(r#"{"expression":"v.a = 1;"},{"randomize":[]}"#);
    assert_eq!(found, [] as [&str; 0]);
    assert!(written.contains(r#""randomize": []"#), "{written}");
}
