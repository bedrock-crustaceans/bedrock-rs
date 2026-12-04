//! The collision component: its radius, the legacy parser's lines for its members and its
//! events.

use bedrock_addon_family_particle::ParticleEffect;
use bedrock_addon_family_particle::component::ParticleMotionCollision;

use crate::common::{
    CEREAL, COMPONENTS, LEGACY, effect, findings, found, loaded, notes_of_what_is_left_out,
};

/// A collision component of `version` whose radius is `radius`.
fn collision(version: &str, radius: &str) -> String {
    effect(
        version,
        &format!(r#""minecraft:particle_motion_collision": {{"collision_radius": {radius}}}"#),
    )
}

fn radius(effect: &ParticleEffect) -> f32 {
    effect
        .components
        .get::<ParticleMotionCollision>()
        .unwrap()
        .collision_radius
}

#[test]
fn a_collision_radius_from_0_to_one_half_is_read_without_a_finding() {
    for version in [LEGACY, CEREAL] {
        for inside in ["0", "0.5", "0.25"] {
            assert_eq!(
                found(&collision(version, inside)),
                [] as [&str; 0],
                "{version} {inside}"
            );
        }
    }
}

/// The legacy parser clamps a radius outside 0 to 0.5, with its line. (The 1.20.80 reader
/// refuses it: `parse::refusals`.)
#[test]
fn a_legacy_collision_radius_outside_0_to_one_half_is_clamped_with_its_line() {
    let at_radius = format!("{COMPONENTS}/minecraft:particle_motion_collision/collision_radius");
    for (outside, clamped, id, line) in [
        (
            "-0.001",
            0.0,
            "radius_too_small",
            "radius is too small, clamping to 0",
        ),
        (
            "-7",
            0.0,
            "radius_too_small",
            "radius is too small, clamping to 0",
        ),
        (
            "0.501",
            0.5,
            "radius_too_large",
            "radius is too large, clamping to 0.5",
        ),
        (
            "9",
            0.5,
            "radius_too_large",
            "radius is too large, clamping to 0.5",
        ),
    ] {
        let effect = loaded(&collision(LEGACY, outside));
        assert_eq!(
            findings(effect.diagnostics()),
            [format!("Error {at_radius} particle/{id}: {line}")]
        );
        assert_eq!(radius(&effect), clamped, "{outside}");
    }
}

/// The legacy parser's lines for a radius that is missing or no number; the radius is 0.
#[test]
fn a_legacy_collision_radius_that_is_missing_or_no_number_is_told() {
    let at_radius = format!("{COMPONENTS}/minecraft:particle_motion_collision/collision_radius");
    let effect = loaded(&effect(
        LEGACY,
        r#""minecraft:particle_motion_collision": {}"#,
    ));
    assert_eq!(
        findings(effect.diagnostics()),
        [format!(
            "Error {at_radius} particle/required_missing: required field does not exist"
        )]
    );
    assert_eq!(radius(&effect), 0.0);
    let effect = loaded(&collision(LEGACY, r#""wide""#));
    assert_eq!(
        findings(effect.diagnostics()),
        [format!(
            "Error {at_radius} particle/radius_not_float: value is not a float"
        )]
    );
}

/// The legacy collision reader tells each member it cannot read, and the member keeps its
/// default.
#[test]
fn the_legacy_collision_reader_tells_each_member_it_cannot_read() {
    let at = format!("{COMPONENTS}/minecraft:particle_motion_collision");
    let effect = loaded(&effect(
        LEGACY,
        r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "collision_drag": "x", "coefficient_of_restitution": [], "expire_on_contact": 1, "events": 3}"#,
    ));
    assert_eq!(
        findings(effect.diagnostics()),
        [
            format!(
                "Error {at}/collision_drag particle/drag_not_float: collision_drag is not a float"
            ),
            format!(
                "Error {at}/coefficient_of_restitution particle/restitution_not_float: coefficient_of_restitution value is not a float"
            ),
            format!(
                "Error {at}/expire_on_contact particle/expire_not_bool: expire_on_contact needs to be true/false"
            ),
            format!(
                "Error {at}/events particle/events_not_pairs: is not an array of min-speed/event pairs"
            ),
        ]
    );
    let stored = effect.components.get::<ParticleMotionCollision>().unwrap();
    assert_eq!(
        (
            stored.collision_drag(),
            stored.coefficient_of_restitution(),
            stored.expire_on_contact()
        ),
        (0.0, 0.0, false)
    );
    assert_eq!(stored.events, None);
}

/// The legacy reader tells each collision event it cannot read; an entry without an `event`
/// goes whole. A `min_speed` of exactly 2 stays as written; below it, and a value that is no
/// number, become 2, noted.
#[test]
fn the_legacy_collision_events_reader_tells_each_entry_and_raises_min_speed_to_2() {
    let at = format!("{COMPONENTS}/minecraft:particle_motion_collision");
    let effect = loaded(&effect(
        LEGACY,
        r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [1, {"min_speed": 3}, {"event": "kept"}, {"event": "floor", "min_speed": 2}, {"event": "raised", "min_speed": 1.999}, {"event": "text", "min_speed": "x"}]}"#,
    ));
    assert_eq!(
        findings(effect.diagnostics()),
        [
            format!(
                "Error {at}/events/0 particle/event_not_pair: event is not a min-speed/event pair"
            ),
            format!("Error {at}/events/1/event particle/no_event_field: no 'event' field!"),
            format!("Info {at}/events/4/min_speed core/invalid_value: invalid value"),
            format!("Info {at}/events/5/min_speed core/invalid_value: invalid value"),
            format!("Info {at}/events/5/min_speed core/invalid_value: invalid value"),
            // The entry without an `event` goes whole.
            format!("Info {at}/events/1 core/dropped_field: field dropped"),
        ]
    );
    let stored = effect.components.get::<ParticleMotionCollision>().unwrap();
    let speeds: Vec<_> = stored
        .events
        .as_ref()
        .unwrap()
        .iter()
        .map(|e| (e.event.as_str(), e.min_speed))
        .collect();
    assert_eq!(
        speeds,
        [
            ("kept", None),
            ("floor", Some(2.0)),
            ("raised", Some(2.0)),
            ("text", Some(2.0))
        ]
    );
}

/// The legacy parser raises `min_speed` to 2 without a line; we note it with an information.
/// (The 1.20.80 reader keeps the value: `parse::components`.)
#[test]
fn a_legacy_min_speed_below_2_is_raised_to_2_with_an_info() {
    let collision = r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [{"event": "e", "min_speed": 0.5}]}"#;
    let legacy = loaded(&effect(LEGACY, collision));
    let stored = legacy.components.get::<ParticleMotionCollision>().unwrap();
    assert_eq!(
        stored.events.as_ref().unwrap().as_slice()[0].min_speed,
        Some(2.0)
    );
    assert_eq!(
        findings(legacy.diagnostics()),
        [
            "Info particle_effect/components/minecraft:particle_motion_collision/events/0/min_speed core/invalid_value: invalid value"
        ]
    );
}

/// A collision event without its `event` goes whole, noted where it is.
#[test]
fn a_legacy_collision_event_without_its_event_is_noted_where_it_is() {
    let collision = effect(
        LEGACY,
        r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [{"event": "e", "min_speed": 3}, {"event": 7, "min_speed": 4}]}"#,
    );
    assert_eq!(
        notes_of_what_is_left_out(&collision),
        [format!(
            "core/dropped_field {COMPONENTS}/minecraft:particle_motion_collision/events/1"
        )]
    );
}
