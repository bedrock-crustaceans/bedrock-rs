//! The sound an event of a particle effect plays is a level sound event of the game.

use bedrock_addon::pack::LinkOptions;

use super::particle::{
    Said, all_said, components, error, legacy_effect, linked, linked_with, placed, with_events,
};
use crate::link::common::hosted;

fn plays(name: &str) -> String {
    with_events(&format!(
        r#""x": {{"sequence": [{{"sound_effect": {{"event_name": "{name}"}}}}]}}"#
    ))
}

const AT: &str = "particle_effect/events/x/sequence/0/sound_effect/event_name";

fn unknown(name: &str) -> Said {
    error("core/unknown_sound", AT, "level sound event", name)
}

#[test]
fn a_level_sound_event_of_the_game_is_no_finding_without_a_host() {
    for name in ["explode", "block.beehive.drip"] {
        assert_eq!(all_said(&linked(&plays(name))), [], "{name}");
    }
}

#[test]
fn a_sound_that_is_no_level_sound_event_is_an_unknown_sound_kept_error() {
    let found = linked(&plays("no_such_sound"));
    placed(&found);
    // The game logs the name at level 3
    //  and the effect keeps the event with
    // `Undefined`: a kept error.
    assert_eq!(all_said(&found), [unknown("no_such_sound")]);
    assert!(found[0].kept);
    assert_eq!(found[0].code.to_string(), "unknown sound event");
}

/// Behind a node the reader of an effect below 1.20.80 leaves out.
#[test]
fn a_sound_behind_a_node_the_older_reader_leaves_out_is_at_the_index_of_the_file() {
    let text = legacy_effect(&format!(
        r#"{}, "events": {{"x": {{"sequence": [7, {{"sound_effect": {{"event_name": "no_such_sound"}}}}]}}}}"#,
        components("")
    ));
    let at = "particle_effect/events/x/sequence/1/sound_effect/event_name";
    assert_eq!(
        all_said(&linked(&text)),
        [error(
            "core/unknown_sound",
            at,
            "level sound event",
            "no_such_sound"
        )]
    );
}

/// The names of the game's events are lower-case, and no case is folded.
#[test]
fn a_sound_name_is_compared_as_written() {
    assert_eq!(all_said(&linked(&plays("Explode"))), [unknown("Explode")]);
    assert_eq!(all_said(&linked(&plays("EXPLODE"))), [unknown("EXPLODE")]);
}

#[test]
fn a_host_answers_for_the_level_sound_events_yes_or_no() {
    let options = LinkOptions::default();
    let host = hosted(&[("level sound event", "demo.boom")]);
    let found = linked_with(&plays("demo.boom"), &[], host.clone(), options);
    assert_eq!(all_said(&found), []);
    // The host is believed when it says no, also for a name the crate knows.
    let found = linked_with(&plays("explode"), &[], host, options);
    assert_eq!(all_said(&found), [unknown("explode")]);
}
