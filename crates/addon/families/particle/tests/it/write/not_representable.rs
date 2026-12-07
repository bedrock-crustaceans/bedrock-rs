//! A value the loader would refuse has no text: `to_json` never returns text this loader does
//! not read, and says where the value is.

use bedrock_addon_core::document::{Content, JsonDocument as _};
use bedrock_addon_core::molang::Molang;
use bedrock_addon_family_particle::component::{
    DistanceEvent, EmitterLifetimeEvents, EmitterRateInstant, ParticleMotionCollision, VectorEvents,
};
use bedrock_addon_family_particle::history::ParticleHistory;
use bedrock_addon_family_particle::{EventNode, ParticleEffect};
use bedrock_addon_json::{EncodeError, Unrepresentable, Value};

use crate::common::{LEGACY, built_effect, context, effect_with, loaded, path};

/// The path of a refusal.
#[track_caller]
fn refused(effect: &ParticleEffect) -> String {
    match effect.to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => at.to_string(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_number_that_is_not_finite_has_no_text() {
    let mut effect = built_effect();
    effect.components.insert(EmitterRateInstant {
        num_particles: Molang::Const(f32::NAN),
        ..EmitterRateInstant::default()
    });
    assert_eq!(
        refused(&effect),
        "particle_effect/components/minecraft:emitter_rate_instant/num_particles"
    );
    let mut effect = built_effect();
    effect.components.insert(ParticleMotionCollision {
        collision_drag: Some(f32::INFINITY),
        ..ParticleMotionCollision::default()
    });
    assert_eq!(
        refused(&effect),
        "particle_effect/components/minecraft:particle_motion_collision/collision_drag"
    );
}

/// A Molang bool is read by no 1.20.80 field: it has no text.
#[test]
fn a_molang_bool_has_no_text() {
    let mut effect = built_effect();
    effect.components.insert(EmitterRateInstant {
        num_particles: Molang::Bool(true),
        ..EmitterRateInstant::default()
    });
    assert_eq!(
        refused(&effect),
        "particle_effect/components/minecraft:emitter_rate_instant/num_particles"
    );
}

/// What the loader's constraints refuse is not written: a collision radius outside 0 to 0.5,
/// a negative looping distance, a texture of more than 256 characters.
#[test]
fn a_value_outside_a_constraint_of_the_loader_has_no_text() {
    let radius = "particle_effect/components/minecraft:particle_motion_collision/collision_radius";
    for (value, fits) in [(0.0, true), (0.5, true), (-0.001, false), (0.501, false)] {
        let mut effect = built_effect();
        effect.components.insert(ParticleMotionCollision {
            collision_radius: value,
            ..ParticleMotionCollision::default()
        });
        if fits {
            drop(loaded(&effect.to_json().unwrap()));
        } else {
            assert_eq!(refused(&effect), radius, "{value}");
        }
    }
    for (value, fits) in [(0.0, true), (-0.5, false)] {
        let mut effect = built_effect();
        effect.components.insert(EmitterLifetimeEvents {
            looping_travel_distance_events: Some(vec![DistanceEvent {
                distance: value,
                effects: VectorEvents::One("e".to_owned()),
                ..DistanceEvent::default()
            }]),
            ..EmitterLifetimeEvents::default()
        });
        if fits {
            drop(loaded(&effect.to_json().unwrap()));
        } else {
            assert_eq!(
                refused(&effect),
                "particle_effect/components/minecraft:emitter_lifetime_events/looping_travel_distance_events/0/distance"
            );
        }
    }
    for (length, fits) in [(256, true), (257, false)] {
        let mut effect = built_effect();
        effect.description.basic_render_parameters.texture = "t".repeat(length);
        if fits {
            drop(loaded(&effect.to_json().unwrap()));
        } else {
            assert_eq!(
                refused(&effect),
                "particle_effect/description/basic_render_parameters/texture"
            );
        }
    }
}

/// An unknown member named like a known one would replace it in the text.
#[test]
fn an_unknown_member_named_like_a_known_one_has_no_text() {
    let mut effect = built_effect();
    effect
        .extra
        .insert("components".to_owned(), Value::from(1_i64));
    assert_eq!(refused(&effect), "particle_effect/components");
    let mut effect = built_effect();
    effect
        .description
        .extra
        .insert("identifier".to_owned(), Value::from("x"));
    assert_eq!(refused(&effect), "particle_effect/description/identifier");
}

/// A chain of nodes of length `depth`, each the only node of the last one's `sequence`.
fn chain(depth: usize) -> EventNode {
    let mut node = EventNode::default();
    for _ in 0..depth {
        let mut outer = EventNode::default();
        outer.sequence = Some(vec![node]);
        node = outer;
    }
    node
}

/// Events nest as deep as a file may be and no deeper: the deepest text the loader reads is
/// written, one level more is refused with a path, and a chain of any length is dropped
/// without using the stack.
#[test]
fn events_nest_to_the_depth_a_file_may_have_and_no_deeper() {
    // `{ particle_effect { events { e {` is 4 levels; each `sequence` step adds `[` and `{`.
    let deepest = (128 - 4) / 2;
    let mut effect = built_effect();
    effect.events = Some([("e".to_owned(), chain(deepest))].into_iter().collect());
    let text = effect.to_json().unwrap();
    assert_eq!(loaded(&text).value(), &effect);
    effect.events = Some([("e".to_owned(), chain(deepest + 1))].into_iter().collect());
    assert!(refused(&effect).starts_with("particle_effect"));
    effect.events = Some([("e".to_owned(), chain(200_000))].into_iter().collect());
    assert!(refused(&effect).starts_with("particle_effect/events/e/sequence/0/"));
    drop(effect);
}

/// A value nested `depth` arrays deep around `1`.
fn nested(depth: usize) -> Value {
    let mut value = Value::from(1_i64);
    for _ in 0..depth {
        value = Value::from(Vec::from_iter([value]));
    }
    value
}

/// A 1.20.80 value has no place for an unknown member at any depth.
#[test]
fn an_unknown_member_of_a_1_20_80_effect_has_no_text() {
    let mut effect = built_effect();
    effect.extra.insert("deep".to_owned(), nested(1));
    match effect.to_json() {
        Err(EncodeError::NotRepresentable { at, what }) => {
            assert_eq!(what, Unrepresentable::Unsupported);
            assert_eq!(at.to_string(), "particle_effect/deep");
        }
        other => panic!("{other:?}"),
    }
}

/// A 1.10.0 value built in code writes an unknown member (its own writer) as deep as a file may
/// be, and the reader reads past it and keeps nothing; one level deeper is refused by core's
/// writer where the text would pass the limit. `{ particle_effect {` is two levels above it.
#[test]
fn an_unknown_member_of_a_1_10_0_effect_has_text_up_to_the_depth_limit() {
    let legacy = effect_with(LEGACY, "");
    let read = || {
        let document =
            ParticleEffect::parse_as_written(&path(), legacy.as_bytes(), &context()).unwrap();
        match document.into_value() {
            ParticleHistory::V1_10_0(effect) => effect,
            other @ (ParticleHistory::V1_20_80(_) | ParticleHistory::V1_26_70(_)) => {
                panic!("{other:?}")
            }
        }
    };
    let mut old = read();
    old.extra.insert("deep".to_owned(), nested(126));
    let text = ParticleHistory::V1_10_0(old.clone()).to_json().unwrap();
    let again = ParticleEffect::parse_as_written(&path(), text.as_bytes(), &context()).unwrap();
    assert_eq!(again.value(), &ParticleHistory::V1_10_0(read()));
    old.extra.insert("deep".to_owned(), nested(127));
    // The array 126 arrays below the member.
    match ParticleHistory::V1_10_0(old).to_json() {
        Err(EncodeError::NotRepresentable { at, what }) => {
            assert_eq!(what, Unrepresentable::TooDeep);
            assert_eq!(
                at.to_string(),
                format!("particle_effect/deep{}", "/0".repeat(126))
            );
        }
        other => panic!("{other:?}"),
    }
}
