//! The emitter's lifetime events: the legacy reader's lines for each member it cannot read.

use bedrock_addon_family_particle::component::EmitterLifetimeEvents;

use crate::common::{COMPONENTS, LEGACY, effect, findings, found, loaded};

/// The legacy reader tells each lifetime event member it cannot read, each looping entry at the
/// index the file has it at, behind an element that is no object; a missing distance reads as
/// 0, and a distance of exactly 0 is kept.
#[test]
fn the_legacy_lifetime_events_reader_tells_each_member_it_cannot_read() {
    let at = format!("{COMPONENTS}/minecraft:emitter_lifetime_events");
    let events = loaded(&effect(
        LEGACY,
        r#""minecraft:emitter_lifetime_events": {"creation_event": 1, "expiration_event": ["a", 2], "timeline": 1, "travel_distance_events": [], "looping_travel_distance_events": [1, {"distance": -1, "effects": "a"}, {"distance": 1}, {"effects": "b"}, {"distance": 0, "effects": ["c"]}]}"#,
    ));
    assert_eq!(
        findings(events.diagnostics()),
        [
            format!("Error {at}/creation_event particle/event_field: Error reading field"),
            format!(
                "Error {at}/expiration_event/1 particle/event_element: Error reading array element"
            ),
            format!("Error {at}/timeline particle/timeline: Error reading timeline"),
            format!(
                "Error {at}/travel_distance_events particle/travel_distance: Error reading travel_distance_events"
            ),
            format!(
                "Error {at}/looping_travel_distance_events/0 particle/looping: Error reading looping_travel_distance_events"
            ),
            format!(
                "Error {at}/looping_travel_distance_events/1 particle/looping_entry: Error reading and individual event from looping_travel_distance_events"
            ),
            format!(
                "Error {at}/looping_travel_distance_events/2 particle/looping_entry: Error reading and individual event from looping_travel_distance_events"
            ),
        ]
    );
    let stored = events.components.get::<EmitterLifetimeEvents>().unwrap();
    let kept: Vec<_> = stored
        .looping_travel_distance_events
        .as_ref()
        .unwrap()
        .iter()
        .map(|e| (e.distance, e.effects.as_slice().to_vec()))
        .collect();
    assert_eq!(
        kept,
        [(0.0, vec!["b".to_owned()]), (0.0, vec!["c".to_owned()])]
    );
    assert_eq!(stored.expiration_event.as_ref().unwrap().as_slice(), ["a"]);
}

/// Looping events that are no array are the game's line.
#[test]
fn legacy_looping_events_that_are_no_array_are_told() {
    let at = format!("{COMPONENTS}/minecraft:emitter_lifetime_events");
    let looping = effect(
        LEGACY,
        r#""minecraft:emitter_lifetime_events": {"looping_travel_distance_events": {}}"#,
    );
    assert_eq!(
        found(&looping),
        [format!(
            "Error {at}/looping_travel_distance_events particle/looping: Error reading looping_travel_distance_events"
        )]
    );
}

/// The legacy parser's line for a looping entry it drops (a negative distance, no effects) is
/// at the index the file has the entry at, behind an entry that is no object.
#[test]
fn a_looping_entry_dropped_behind_one_left_out_is_told_at_the_index_of_the_file() {
    let document = loaded(&effect(
        LEGACY,
        r#""minecraft:emitter_lifetime_events": {"looping_travel_distance_events": [7, {"distance": 1, "effects": "e"}, 7, {"distance": -1, "effects": "e"}]}"#,
    ));
    let at = "particle_effect/components/minecraft:emitter_lifetime_events/looping_travel_distance_events";
    let told: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.severity >= bedrock_addon_core::diagnostic::Severity::Warning)
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        told,
        [format!("{at}/0"), format!("{at}/2"), format!("{at}/3")]
    );
}
