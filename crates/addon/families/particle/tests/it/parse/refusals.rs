//! What the 1.20.80 reader refuses: a value of the wrong type or outside its set or range, a
//! member or component it does not know, `null`. Its slice is registered with the strict mask
//! 0xfffc, so each of these refuses the document where the legacy parser reads on.

use crate::common::{
    CEREAL, COMPONENTS, LEGACY, UNKNOWN_AT_EVERY_LEVEL, effect, effect_with, errors, findings,
    found, refusal, refusals, rejected, texts,
};

/// Each `(components, path, finding)` is refused with the finding at the path.
#[track_caller]
fn refused_at_their_paths(cases: &[(&str, &str, &str)]) {
    for &(components, at, code) in cases {
        assert_eq!(
            refusal(&effect(CEREAL, components)),
            format!("Error {COMPONENTS}/{at} {code}"),
            "{components}"
        );
    }
}

/// A member of an emitter component of the wrong type or outside its set is refused at its
/// path.
#[test]
fn a_wrong_emitter_component_value_is_refused_at_its_path() {
    refused_at_their_paths(&[
        (
            r#""minecraft:emitter_local_space": {"position": 1}"#,
            "minecraft:emitter_local_space/position",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_local_space": 1"#,
            "minecraft:emitter_local_space",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_appearance_lighting": []"#,
            "minecraft:particle_appearance_lighting",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_lifetime_once": []"#,
            "minecraft:emitter_lifetime_once",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_shape_sphere": {"direction": "up"}"#,
            "minecraft:emitter_shape_sphere/direction",
            "core/invalid_value: invalid value",
        ),
        (
            r#""minecraft:emitter_shape_sphere": {"direction": 1}"#,
            "minecraft:emitter_shape_sphere/direction",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_shape_disc": {"plane_normal": "w"}"#,
            "minecraft:emitter_shape_disc/plane_normal",
            "core/invalid_value: invalid value",
        ),
        (
            r#""minecraft:emitter_shape_sphere": {"surface_only": "yes"}"#,
            "minecraft:emitter_shape_sphere/surface_only",
            "core/invalid_type: wrong JSON type",
        ),
    ]);
}

/// The same, for the members of the particle components.
#[test]
fn a_wrong_particle_component_value_is_refused_at_its_path() {
    refused_at_their_paths(&[
        (
            r#""minecraft:particle_kill_plane": [0, 1, 0]"#,
            "minecraft:particle_kill_plane",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_kill_plane": [0, 1, 0, "x"]"#,
            "minecraft:particle_kill_plane/3",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_expire_if_in_blocks": "minecraft:air""#,
            "minecraft:particle_expire_if_in_blocks",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_expire_if_not_in_blocks": ["a", 1]"#,
            "minecraft:particle_expire_if_not_in_blocks/1",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_initial_speed": [1, 2]"#,
            "minecraft:particle_initial_speed",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_initial_speed": true"#,
            "minecraft:particle_initial_speed",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_lifetime_events": {"creation_event": 1}"#,
            "minecraft:emitter_lifetime_events/creation_event",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_lifetime_events": {"creation_event": ["a", 1]}"#,
            "minecraft:emitter_lifetime_events/creation_event/1",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_lifetime_events": {"timeline": []}"#,
            "minecraft:emitter_lifetime_events/timeline",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:emitter_lifetime_events": {"looping_travel_distance_events": [{"distance": -0.5, "effects": "e"}]}"#,
            "minecraft:emitter_lifetime_events/looping_travel_distance_events/0/distance",
            "core/invalid_value: invalid value",
        ),
        (
            r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "direction": {"mode": "sideways"}}"#,
            "minecraft:particle_appearance_billboard/direction/mode",
            "core/invalid_value: invalid value",
        ),
        (
            r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "uv": {"texture_width": 16.5}}"#,
            "minecraft:particle_appearance_billboard/uv/texture_width",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "uv": {"flipbook": {"base_UV": [0, 0], "max_frame": 1, "size_UV": [1]}}}"#,
            "minecraft:particle_appearance_billboard/uv/flipbook/size_UV",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_appearance_tinting": {"color": [1, 1]}"#,
            "minecraft:particle_appearance_tinting/color",
            "core/invalid_type: wrong JSON type",
        ),
        (
            r#""minecraft:particle_appearance_tinting": {"color": 1}"#,
            "minecraft:particle_appearance_tinting/color",
            "core/invalid_type: wrong JSON type",
        ),
    ]);
}

/// A distance of exactly 0 is inside the constraint.
#[test]
fn a_looping_distance_of_0_is_read() {
    let zero = r#""minecraft:emitter_lifetime_events": {"looping_travel_distance_events": [{"distance": 0, "effects": "e"}]}"#;
    assert_eq!(found(&effect(CEREAL, zero)), [] as [&str; 0]);
}

/// A member of a curve or an event of the wrong type or outside its set is refused at its
/// path.
#[test]
fn a_wrong_curve_or_event_value_is_refused_at_its_path() {
    for (members, at) in [
        (r#""curves": []"#, "curves"),
        (r#""events": []"#, "events"),
        (r#""events": {"e": 1}"#, "events/e"),
        (r#""events": {"e": {"sequence": {}}}"#, "events/e/sequence"),
        (r#""events": {"e": {"log": 1}}"#, "events/e/log"),
        (
            r#""events": {"e": {"expression": true}}"#,
            "events/e/expression",
        ),
        (r#""curves": {"variable.c": 1}"#, "curves/variable.c"),
        (
            r#""curves": {"variable.c": {"type": 1, "input": 0, "nodes": []}}"#,
            "curves/variable.c/type",
        ),
        (
            r#""curves": {"variable.c": {"type": "linear", "input": 0, "nodes": {}}}"#,
            "curves/variable.c/nodes",
        ),
        (
            r#""curves": {"variable.c": {"type": "bezier_chain", "input": 0, "nodes": []}}"#,
            "curves/variable.c/nodes",
        ),
        (
            r#""curves": {"variable.c": {"type": "bezier_chain", "input": 0, "nodes": {"0": 1}}}"#,
            "curves/variable.c/nodes/0",
        ),
    ] {
        assert_eq!(
            refusal(&effect_with(CEREAL, members)),
            format!("Error particle_effect/{at} core/invalid_type: wrong JSON type"),
            "{members}"
        );
    }
    assert_eq!(
        refusal(&effect_with(
            CEREAL,
            r#""events": {"e": {"particle_effect": {"effect": "x", "type": "none"}}}"#
        )),
        "Error particle_effect/events/e/particle_effect/type core/invalid_value: invalid value"
    );
}

/// The 1.20.80 reader reads the strict document input, so a member written `null` is present
/// and fails its type.
#[test]
fn a_null_member_refuses_a_1_20_80_document() {
    let rate = r#""minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": null}"#;
    let refused = rejected(&effect(CEREAL, rate));
    assert!(
        errors(&refused)
            .iter()
            .any(|f| f.code.id() == "core/invalid_type"
                && f.location.json_path.to_string()
                    == format!("{COMPONENTS}/minecraft:emitter_rate_instant/num_particles")),
        "{:?}",
        findings(&refused)
    );
    let refused = rejected(&effect_with(CEREAL, r#""curves": null"#));
    assert!(
        errors(&refused)
            .iter()
            .any(|f| f.code.id() == "core/invalid_type"
                && f.location.json_path.to_string() == "particle_effect/curves"),
        "{:?}",
        findings(&refused)
    );
    // The legacy parser keeps its own reading: its Molang reader's line, and the document
    // loads.
    assert_eq!(
        found(&effect(LEGACY, rate)),
        [format!(
            "Error {COMPONENTS}/minecraft:emitter_rate_instant/num_particles particle/not_molang: field is not a number or a Molang expression"
        )]
    );
}

/// An unknown member refuses a 1.20.80 document, in a component and at the top of the payload.
#[test]
fn an_unknown_member_refuses_a_1_20_80_document() {
    let sphere = r#""minecraft:emitter_shape_sphere": {"radius": 1, "radious": 2}"#;
    let refused = rejected(&effect(CEREAL, sphere));
    assert!(
        findings(&refused).contains(&format!(
            "Error {COMPONENTS}/minecraft:emitter_shape_sphere/radious core/unrecognized_field: unrecognized field"
        )),
        "{:?}",
        findings(&refused)
    );
    let refused = rejected(&effect_with(CEREAL, r#""zz": 1"#));
    assert!(
        findings(&refused).contains(
            &"Error particle_effect/zz core/unrecognized_field: unrecognized field".to_owned()
        ),
        "{:?}",
        findings(&refused)
    );
}

#[test]
fn an_unknown_member_at_every_level_refuses_a_1_20_80_document() {
    let cereal =
        format!(r#"{{"format_version": "1.26.10", "particle_effect": {UNKNOWN_AT_EVERY_LEVEL}}}"#);
    let errors = rejected(&cereal);
    assert_eq!(
        findings(&errors)
            .iter()
            .filter(|line| line.starts_with("Error") && line.contains("core/unrecognized_field"))
            .count(),
        7,
        "{:#?}",
        findings(&errors)
    );
}

/// The 1.20.80 slice is registered with the strict mask 0xfffc: an unknown component refuses
/// the document (the legacy parser reads past it).
#[test]
fn an_unknown_component_refuses_a_1_20_80_document() {
    let cereal = rejected(&effect(CEREAL, r#""x:y": {"a": 1}"#));
    assert!(
        findings(&cereal).contains(
            &"Error particle_effect/components/x:y core/unrecognized_component: unrecognized component"
                .to_owned()
        ),
        "{:?}",
        findings(&cereal)
    );
}

/// From 1.20.80 a component without a name is an unknown component like any other.
#[test]
fn a_component_without_a_name_refuses_a_1_20_80_document() {
    let unnamed = rejected(&effect(CEREAL, r#""": {"a": 1}"#));
    assert_eq!(
        findings(&unnamed),
        [format!(
            "Error {COMPONENTS}/ core/unrecognized_component: unrecognized component"
        )]
    );
}

/// The legacy registry's 30th name has no 1.20.80 type: from 1.20.80 it is an unknown
/// component.
#[test]
fn the_camera_distance_fade_refuses_a_1_20_80_document() {
    let fade = "minecraft:particle_appearance_camera_distance_fade";
    let cereal = rejected(&effect(
        "1.26.30",
        &format!(r#""{fade}": {{"distance": [4, 16], "alpha": [1, 0]}}"#),
    ));
    assert_eq!(
        findings(&cereal),
        [format!(
            "Error {COMPONENTS}/{fade} core/unrecognized_component: unrecognized component"
        )]
    );
}

/// The 1.20.80 reader reports a bad element of an array at its own index.
#[test]
fn a_1_20_80_array_element_of_the_wrong_type_is_refused_at_its_index() {
    let cereal = effect(
        CEREAL,
        r#""minecraft:particle_appearance_billboard": {"size": [1, true]}"#,
    );
    assert_eq!(
        refusal(&cereal),
        format!(
            "Error {COMPONENTS}/minecraft:particle_appearance_billboard/size/1 core/invalid_type: wrong JSON type"
        )
    );
}

/// The 1.20.80 reader's array has a fixed size: one too few or one too many is refused.
#[test]
fn a_1_20_80_array_of_another_length_is_refused() {
    let at_member = "particle_effect/components/minecraft:emitter_shape_box/half_dimensions";
    let shape = r#""minecraft:emitter_shape_box": {"half_dimensions": [1, 2]}"#;
    assert_eq!(
        texts(&rejected(&effect(CEREAL, shape))),
        [format!(
            "Error {at_member} core/invalid_type: wrong JSON type"
        )]
    );
    let four = r#""minecraft:emitter_shape_box": {"half_dimensions": [1, 2, 3, 4]}"#;
    assert_eq!(
        refusals(&effect(CEREAL, four)),
        [(at_member.to_owned(), "core/invalid_type")]
    );
}

/// A collision radius outside 0 to 0.5 refuses a 1.20.80 document (the legacy parser clamps
/// it).
#[test]
fn a_collision_radius_outside_0_to_one_half_refuses_a_1_20_80_document() {
    let at_radius = format!("{COMPONENTS}/minecraft:particle_motion_collision/collision_radius");
    for outside in ["-0.001", "-7", "0.501", "9"] {
        let text = effect(
            CEREAL,
            &format!(r#""minecraft:particle_motion_collision": {{"collision_radius": {outside}}}"#),
        );
        assert_eq!(
            refusal(&text),
            format!("Error {at_radius} core/invalid_value: invalid value"),
            "{outside}"
        );
    }
}
