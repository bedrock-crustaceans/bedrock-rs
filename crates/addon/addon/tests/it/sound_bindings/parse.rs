//! Reading `sounds.json` out of a stack: the ranges, the sounds named by a string or an
//! object, the events and the `base` chains.

use bedrock_addon::families::sound_bindings::SoundRange;

use super::common::{BINDINGS, copies, expect_clean, range};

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

#[test]
fn a_range_is_read_by_its_form() {
    let stack = copies(BINDINGS, &[RANGES]);
    let events = &stack.sound_bindings().individual_event_sounds.events;
    let pitch = |event: &str| events[event].pitch;
    assert_eq!(pitch("attack"), range(0.8, 0.8));
    assert_eq!(pitch("break"), range(0.8, 1.2));
    assert_eq!(pitch("burp"), range(0.9, 0.9));
    // A missing bound keeps the table's; `max` is never below `min`.
    assert_eq!(pitch("death"), range(0.5, 0.75));
    assert_eq!(pitch("drink"), range(1.0, 1.0));
    assert_eq!(pitch("eat"), range(0.25, 0.75));
    assert_eq!(pitch("fall"), range(0.9, 0.9));
    assert_eq!(pitch("fizz"), range(0.25, 2.0));
    // Elements past the second are ignored.
    assert_eq!(pitch("hurt"), range(1.0, 3.0));
    assert_eq!(pitch("step"), range(0.25, 0.75));
    assert_eq!(pitch("thorns"), range(0.5, 1.5));
    assert_eq!(pitch("swim"), range(0.0, 0.0));
}

#[test]
fn the_volume_no_one_sets_is_the_unset_range() {
    let stack = copies(BINDINGS, &[RANGES]);
    let events = &stack.sound_bindings().individual_event_sounds.events;
    assert!(events["attack"].volume.is_unset());
    assert_eq!(events["attack"].volume, range(-1.0, -1.0));
}

#[test]
fn a_sound_given_as_a_name_takes_the_table_ranges_and_other_types_read_as_none() {
    let stack = copies(BINDINGS, &[NAMED_SOUNDS]);
    let named = &stack.sound_bindings().individual_named_sounds.sounds;
    let read: Vec<(&str, &str)> = named
        .iter()
        .map(|(k, v)| (k.as_str(), v.sound.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            ("a", "x"),
            ("b", ""),
            ("c", "true"),
            ("d", ""),
            ("e", ""),
            ("f", "")
        ]
    );
    assert_eq!(named["a"].volume, range(0.5, 0.5));
    assert_eq!(named["f"].volume, range(2.0, 2.0));
}

#[test]
fn event_names_fold_case_and_the_later_sorted_key_wins() {
    let stack = copies(
        BINDINGS,
        &[r#"{"individual_event_sounds": {"events": {"break": "lower", "Break": "upper"}}}"#],
    );
    let sounds = stack.sound_bindings();
    let events = &sounds.individual_event_sounds.events;
    assert_eq!(events.len(), 1);
    // `Break` sorts before `break`.
    assert_eq!(events["break"].sound, "lower");
    expect_clean(sounds);
}

#[test]
fn a_block_base_chain_fills_missing_events() {
    let stack = copies(
        BINDINGS,
        &[r#"{"block_sounds": {
            "a": {"base": "b", "events": {"break": "a.break"}},
            "b": {"base": "c", "events": {"break": "b.break", "hit": "b.hit"}},
            "c": {"events": {"place": "c.place", "hit": "c.hit"}}}}"#],
    );
    let sounds = stack.sound_bindings();
    let a = &sounds.block_sounds["a"];
    assert_eq!(a.base, "b");
    // The table holds what each type writes; an event it lacks is its base chain's, the
    // nearer definition first.
    assert_eq!(a.sounds.events.len(), 1);
    let sound = |block: &str, event: &str| {
        sounds
            .block_sound(block, event)
            .map(|sound| sound.sound.as_str())
    };
    assert_eq!(sound("a", "break"), Some("a.break"));
    assert_eq!(sound("a", "hit"), Some("b.hit"));
    assert_eq!(sound("a", "place"), Some("c.place"));
    assert_eq!(sound("b", "place"), Some("c.place"));
    assert_eq!(sound("c", "break"), None);
    assert_eq!(sound("a", "step"), None);
    assert_eq!(sound("nope", "hit"), None);
    assert_eq!(sounds.block_sounds["c"].sounds.events.len(), 2);
    expect_clean(sounds);
}

#[test]
fn a_type_that_leads_into_a_cycle_inherits_from_all_of_it() {
    let stack = copies(BINDINGS, &[LEADS_INTO_CYCLE]);
    let sounds = stack.sound_bindings();
    let sound = |block: &str, event: &str| {
        sounds
            .block_sound(block, event)
            .map(|sound| sound.sound.as_str())
    };
    // The whole cycle is passed once before the chain closes.
    assert_eq!(sound("tail", "place"), Some("a.place"));
    assert_eq!(sound("tail", "hit"), Some("b.hit"));
    assert_eq!(sound("far", "hit"), Some("b.hit"));
    assert_eq!(sound("far", "step"), None);
    // The same when the types that lead in are resolved before the cycle is.
    assert_eq!(sound("0tail", "hit"), Some("b.hit"));
    assert_eq!(sound("0far", "hit"), Some("b.hit"));
    assert_eq!(sound("0far", "place"), Some("a.place"));
    assert_eq!(sound("a", "hit"), Some("b.hit"));
    assert_eq!(sound("b", "place"), Some("a.place"));
}

#[test]
fn what_a_chain_reached_before_it_closed_is_still_inherited_and_no_lookup_runs_on() {
    let stack = copies(BINDINGS, &[CYCLE_AND_UNKNOWN_BASE]);
    let sounds = stack.sound_bindings();
    assert_eq!(sounds.block_sound("a", "hit").unwrap().sound, "b.hit");
    assert!(sounds.block_sound("b", "break").is_none());
    assert!(sounds.block_sound("self", "hit").is_none());
    assert!(sounds.block_sound("d", "hit").is_none());
}

#[test]
fn an_entry_that_is_no_object_registers_an_empty_type() {
    let stack = copies(
        BINDINGS,
        &[
            r#"{"entity_sounds": {"defaults": "x", "entities": {"pig": 3}},
              "block_sounds": {"stone": "x"}}"#,
        ],
    );
    let sounds = stack.sound_bindings();
    assert!(sounds.block_sounds["stone"].sounds.events.is_empty());
    assert!(
        sounds.entity_sounds.entities["pig"]
            .sounds
            .events
            .is_empty()
    );
}

#[test]
fn named_sounds_compare_with_case() {
    let stack = copies(
        BINDINGS,
        &[r#"{"individual_named_sounds": {"sounds": {"A": "x", "a": "y"}}}"#],
    );
    assert_eq!(
        stack.sound_bindings().individual_named_sounds.sounds.len(),
        2
    );
}

#[test]
fn a_legacy_ambient_event_is_also_a_named_sound() {
    let stack = copies(
        BINDINGS,
        &[
            r#"{"individual_event_sounds": {"events": {"ambient.cave": "cave", "ambient.warped_forest.mood": "mood", "break": "b"}},
              "individual_named_sounds": {"sounds": {"ambient.warped_forest.mood": "own"}}}"#,
        ],
    );
    let named = &stack.sound_bindings().individual_named_sounds.sounds;
    assert_eq!(named["ambient.cave"].sound, "cave");
    // A named sound of that name stays.
    assert_eq!(named["ambient.warped_forest.mood"].sound, "own");
    // No other event becomes a named sound.
    assert!(!named.contains_key("break"));
    assert_eq!(named.len(), 2);
}

#[test]
fn the_ambient_fallback_runs_without_the_named_sounds_section() {
    let stack = copies(
        BINDINGS,
        &[r#"{"individual_event_sounds": {"events": {"ambient.cave": "cave"}}}"#],
    );
    assert_eq!(
        stack.sound_bindings().individual_named_sounds.sounds["ambient.cave"].sound,
        "cave"
    );
}

#[test]
fn an_entity_with_a_variant_error_is_kept_with_its_map() {
    let stack = copies(BINDINGS, &[&variants_text()]);
    let entities = &stack.sound_bindings().entity_sounds.entities;
    assert!(entities["none"].variants.is_none());
    let empty = entities["empty"].variants.as_ref().unwrap();
    assert!(empty.key.is_none() && empty.map.is_empty());
    // The entity and its map are kept whatever the key.
    assert_eq!(
        entities["no_key"].variants.as_ref().unwrap().map["baby"].events["ambient"].sound,
        "v"
    );
    let fine = entities["fine"].variants.as_ref().unwrap();
    assert_eq!(fine.key.as_ref().unwrap().as_str(), "'baby'");
}

#[test]
fn a_variant_starts_from_fresh_table_ranges() {
    let stack = copies(
        BINDINGS,
        &[
            r#"{"entity_sounds": {"entities": {"cat": {"volume": 0.5, "events": {"ambient": "a"},
            "variants": {"key": "'x'", "map": {"x": {"events": {"ambient": "b"}}}}}}}}"#,
        ],
    );
    let cat = &stack.sound_bindings().entity_sounds.entities["cat"];
    assert_eq!(cat.sounds.events["ambient"].volume, range(0.5, 0.5));
    assert!(
        cat.variants.as_ref().unwrap().map["x"].events["ambient"]
            .volume
            .is_unset()
    );
}

#[test]
fn interactive_sounds_default_their_ranges_to_one() {
    let stack = copies(BINDINGS, &[INTERACTIVE]);
    let interactive = &stack.sound_bindings().interactive_sounds.entity_sounds;
    let step = &interactive.defaults.events["step"]["default"];
    assert_eq!(
        (step.volume, step.pitch),
        (range(1.0, 1.0), range(1.0, 1.0))
    );
}

#[test]
fn an_empty_inner_key_of_an_interactive_event_is_skipped() {
    let stack = copies(BINDINGS, &[INTERACTIVE]);
    let interactive = &stack.sound_bindings().interactive_sounds.entity_sounds;
    let cow = &interactive.entities["cow"].sounds.events;
    assert_eq!(cow["step"].len(), 1, "the empty inner key is skipped");
    assert_eq!(cow["step"]["stone"].volume, range(0.5, 0.5));
    assert_eq!(cow["step"]["stone"].pitch, SoundRange::ONE);
}

#[test]
fn an_interactive_entity_without_events_has_none() {
    let stack = copies(BINDINGS, &[INTERACTIVE]);
    let interactive = &stack.sound_bindings().interactive_sounds.entity_sounds;
    assert!(interactive.entities["bare"].sounds.events.is_empty());
}
