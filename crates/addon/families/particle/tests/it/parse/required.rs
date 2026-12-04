//! The members the 1.20.80 reader requires: each refuses the document when it is missing,
//! where the legacy parser has a fallback.

use crate::common::{
    BASE, CEREAL, DESCRIPTION, effect, effect_with, found, refusal, rejected, texts,
};

/// Every component member the 1.20.80 reader requires is refused when it is missing.
#[test]
fn every_required_component_member_is_refused_when_missing() {
    let billboard = |rest: &str| {
        format!(r#""minecraft:particle_appearance_billboard": {{"size": [1, 1], {rest}}}"#)
    };
    let cases: Vec<(String, String)> = vec![
        (r#""minecraft:emitter_rate_instant": {}"#.into(), "components/minecraft:emitter_rate_instant/num_particles".into()),
        (r#""minecraft:emitter_rate_steady": {"max_particles": 1}"#.into(), "components/minecraft:emitter_rate_steady/spawn_rate".into()),
        (r#""minecraft:emitter_rate_steady": {"spawn_rate": 1}"#.into(), "components/minecraft:emitter_rate_steady/max_particles".into()),
        (r#""minecraft:emitter_rate_manual": {}"#.into(), "components/minecraft:emitter_rate_manual/max_particles".into()),
        (r#""minecraft:emitter_shape_box": {}"#.into(), "components/minecraft:emitter_shape_box/half_dimensions".into()),
        (r#""minecraft:particle_appearance_billboard": {}"#.into(), "components/minecraft:particle_appearance_billboard/size".into()),
        (billboard(r#""direction": {}"#), "components/minecraft:particle_appearance_billboard/direction/mode".into()),
        (billboard(r#""uv": {"flipbook": {"max_frame": 1}}"#), "components/minecraft:particle_appearance_billboard/uv/flipbook/base_UV".into()),
        (billboard(r#""uv": {"flipbook": {"base_UV": [0, 0]}}"#), "components/minecraft:particle_appearance_billboard/uv/flipbook/max_frame".into()),
        (r#""minecraft:particle_appearance_tinting": {"color": {"interpolant": 0}}"#.into(), "components/minecraft:particle_appearance_tinting/color/gradient".into()),
        (r#""minecraft:particle_appearance_tinting": {"color": {"gradient": []}}"#.into(), "components/minecraft:particle_appearance_tinting/color/interpolant".into()),
        (r#""minecraft:particle_motion_collision": {}"#.into(), "components/minecraft:particle_motion_collision/collision_radius".into()),
        (r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": [{}]}"#.into(), "components/minecraft:particle_motion_collision/events/0/event".into()),
        (r#""minecraft:particle_motion_collision": {"collision_radius": 0.1, "events": {"min_speed": 1}}"#.into(), "components/minecraft:particle_motion_collision/events/event".into()),
        (r#""minecraft:emitter_lifetime_events": {"looping_travel_distance_events": [{"effects": "e"}]}"#.into(), "components/minecraft:emitter_lifetime_events/looping_travel_distance_events/0/distance".into()),
        (r#""minecraft:emitter_lifetime_events": {"looping_travel_distance_events": [{"distance": 1}]}"#.into(), "components/minecraft:emitter_lifetime_events/looping_travel_distance_events/0/effects".into()),
    ];
    for (components, at) in cases {
        assert_eq!(
            refusal(&effect(CEREAL, &components)),
            format!(
                "Error particle_effect/{at} core/missing_required_field: missing required field"
            ),
            "{components}"
        );
    }
}

/// Every member of a curve or an event the 1.20.80 reader requires is refused when it is
/// missing.
#[test]
fn every_required_member_of_a_curve_or_an_event_is_refused_when_missing() {
    let members: Vec<(&str, &str)> = vec![
        (
            r#""curves": {"variable.c": {"input": 0, "nodes": [0]}}"#,
            "curves/variable.c/type",
        ),
        (
            r#""curves": {"variable.c": {"type": "linear", "input": 0}}"#,
            "curves/variable.c/nodes",
        ),
        (
            r#""curves": {"variable.c": {"type": "linear", "nodes": [0]}}"#,
            "curves/variable.c/input",
        ),
        (
            r#""curves": {"variable.c": {"type": "bezier", "nodes": [0, 0, 0, 0]}}"#,
            "curves/variable.c/input",
        ),
        (
            r#""curves": {"variable.c": {"type": "catmull_rom", "input": 0}}"#,
            "curves/variable.c/nodes",
        ),
        (
            r#""curves": {"variable.c": {"type": "bezier_chain", "input": 0}}"#,
            "curves/variable.c/nodes",
        ),
        (
            r#""curves": {"variable.c": {"type": "bezier_chain", "nodes": {}}}"#,
            "curves/variable.c/input",
        ),
        (
            r#""events": {"e": {"randomize": [{}]}}"#,
            "events/e/randomize/0/weight",
        ),
        (
            r#""events": {"e": {"sequence": [{"randomize": [{"weight": 1}, {}]}]}}"#,
            "events/e/sequence/0/randomize/1/weight",
        ),
        (
            r#""events": {"e": {"particle_effect": {"type": "emitter"}}}"#,
            "events/e/particle_effect/effect",
        ),
        (
            r#""events": {"e": {"particle_effect": {"effect": "x"}}}"#,
            "events/e/particle_effect/type",
        ),
        (
            r#""events": {"e": {"sound_effect": {}}}"#,
            "events/e/sound_effect/event_name",
        ),
    ];
    for (members, at) in members {
        assert_eq!(
            refusal(&effect_with(CEREAL, members)),
            format!(
                "Error particle_effect/{at} core/missing_required_field: missing required field"
            ),
            "{members}"
        );
    }
}

/// A curve without `nodes` is one finding, the missing member: the node-count line is about
/// a list that is there.
#[test]
fn a_curve_without_nodes_is_told_only_of_the_missing_member() {
    let d = rejected(&effect_with(
        CEREAL,
        r#""curves": {"variable.c": {"type": "bezier", "input": 0}}"#,
    ));
    assert_eq!(
        texts(&d),
        [
            "Error particle_effect/curves/variable.c/nodes core/missing_required_field: missing required field"
        ]
    );
}

/// The payload's own two: the description and the components.
#[test]
fn the_description_and_the_components_are_required() {
    assert_eq!(
        refusal(r#"{"format_version": "1.26.10", "particle_effect": {"components": {}}}"#),
        "Error particle_effect/description core/missing_required_field: missing required field"
    );
    assert_eq!(
        refusal(&format!(
            r#"{{"format_version": "1.26.10", "particle_effect": {{{DESCRIPTION}}}}}"#
        )),
        "Error particle_effect/components core/missing_required_field: missing required field"
    );
    // Beside curves and events, which the legacy parser reads before the components.
    let curves = r#""curves": {"variable.c": {"type": "linear", "input": 0, "nodes": [0]}}, "events": {"e": {"log": "x"}}"#;
    assert_eq!(
        refusal(&format!(
            r#"{{"format_version": "{CEREAL}", "particle_effect": {{{DESCRIPTION}, {curves}}}}}"#
        )),
        "Error particle_effect/components core/missing_required_field: missing required field"
    );
}

/// `basic_render_parameters`, its `material` and its `texture` are required.
#[test]
fn the_render_parameters_are_required() {
    let brp = "particle_effect/description/basic_render_parameters";
    let with = |description: &str| {
        format!(
            r#"{{"format_version": "{CEREAL}", "particle_effect": {{"description": {description}, "components": {{{BASE}}}, "curves": {{"variable.c": {{"type": "linear", "input": 0, "nodes": [0]}}}}}}}}"#
        )
    };
    for (description, at) in [
        (r#"{"identifier": "demo:x"}"#, brp.to_owned()),
        (
            r#"{"identifier": "demo:x", "basic_render_parameters": {"texture": "t"}}"#,
            format!("{brp}/material"),
        ),
        (
            r#"{"identifier": "demo:x", "basic_render_parameters": {"material": "m"}}"#,
            format!("{brp}/texture"),
        ),
    ] {
        assert_eq!(
            refusal(&with(description)),
            format!("Error {at} core/missing_required_field: missing required field"),
            "{description}"
        );
    }
}

/// With every required member, an effect without a component loads.
#[test]
fn an_effect_with_every_required_member_and_no_component_loads() {
    assert_eq!(
        found(&format!(
            r#"{{"format_version": "1.26.10", "particle_effect": {{{DESCRIPTION}, "components": {{}}}}}}"#
        )),
        [] as [&str; 0]
    );
}

/// Four members the legacy parser has a fallback for (the game refuses the 1.20.80
/// document; so do we): a box's `half_dimensions`, a tint's `color`, a billboard direction's
/// `mode` and a random option's `weight`.
#[test]
fn the_members_the_legacy_parser_has_a_fallback_for_are_required() {
    let components = "particle_effect/components";
    let cereal = rejected(&effect(
        CEREAL,
        r#""minecraft:emitter_shape_box": {"offset": [1, 2, 3]}"#,
    ));
    assert_eq!(
        texts(&cereal),
        [format!(
            "Error {components}/minecraft:emitter_shape_box/half_dimensions core/missing_required_field: missing required field"
        )]
    );
    let tinting = r#""minecraft:particle_appearance_tinting": {}"#;
    assert_eq!(
        texts(&rejected(&effect(CEREAL, tinting))),
        [format!(
            "Error {components}/minecraft:particle_appearance_tinting/color core/missing_required_field: missing required field"
        )]
    );
    let billboard = r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "direction": {"custom_direction": [0, 1, 0]}}"#;
    assert_eq!(
        texts(&rejected(&effect(CEREAL, billboard))),
        [format!(
            "Error {components}/minecraft:particle_appearance_billboard/direction/mode core/missing_required_field: missing required field"
        )]
    );
    let events = r#""events": {"e": {"randomize": [{"log": "x"}]}}"#;
    assert_eq!(
        texts(&rejected(&effect_with(CEREAL, events))),
        [
            "Error particle_effect/events/e/randomize/0/weight core/missing_required_field: missing required field"
        ]
    );
}
