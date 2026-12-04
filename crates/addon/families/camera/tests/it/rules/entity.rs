//! The findings of a camera entity document.

use crate::common::*;

fn at(path: &str) -> String {
    format!("minecraft:camera_entity/{path}")
}

fn component_at(path: &str) -> String {
    at(&format!("components/{path}"))
}

const LIMIT: &str = "minecraft:camera_entity/components/minecraft:target/horizontal_rotation_limit";

fn target(limit: &str) -> String {
    entity_json(
        "minecraft:free",
        &format!(r#""minecraft:target": {{"horizontal_rotation_limit": {limit}}}"#),
    )
}

#[test]
fn a_horizontal_limit_outside_0_to_360_is_refused() {
    for outside in ["[0, 400]", "[-1, 0]", "[360.5, 0]"] {
        let d = rejects(entity(&target(outside)));
        assert_eq!(
            errors(&d),
            [finding(
                "camera/target_horizontal_range",
                LIMIT,
                "x and y components of the horizontal rotation must be in the [0, 360] range."
            )],
            "{outside}"
        );
    }
}

#[test]
fn a_horizontal_limit_summing_over_360_is_refused() {
    let d = rejects(entity(&target("[200, 200]")));
    assert_eq!(
        errors(&d),
        [finding(
            "camera/target_horizontal_sum",
            LIMIT,
            "The sum of the [x, y] horizontal rotation limits must not exceed 360.0 degrees."
        )]
    );
}

#[test]
fn horizontal_limits_up_to_a_sum_of_360_load() {
    loads(entity(&target("[0, 360]")));
    loads(entity(&target("[180, 180]")));
}

#[test]
fn an_entity_identifier_without_a_namespace_and_a_name_is_refused() {
    for identifier in ["free", "a:b:c", ""] {
        let d = rejects(entity(&entity_json(identifier, "")));
        assert_eq!(
            errors(&d),
            [finding(
                "camera/entity_identifier",
                &at("description/identifier"),
                "\"identifier\" must contain a namespace and a name, separated by a colon"
            )],
            "{identifier}"
        );
    }
}

#[test]
fn values_outside_the_ranges_of_a_component_are_refused() {
    for (component, path, text) in [
        (
            r#""minecraft:camera_orbit": {"radius": 0.05}"#,
            "minecraft:camera_orbit/radius",
            range("0.100000", "64"),
        ),
        (
            r#""minecraft:camera_orbit": {"radius": 64.5}"#,
            "minecraft:camera_orbit/radius",
            range("0.100000", "64"),
        ),
        (
            r#""minecraft:camera_orbit": {"polar_angle_min": -1}"#,
            "minecraft:camera_orbit/polar_angle_min",
            range("0", "180"),
        ),
        (
            r#""minecraft:camera_orbit": {"polar_angle_max": 181}"#,
            "minecraft:camera_orbit/polar_angle_max",
            range("0", "180"),
        ),
        (
            r#""minecraft:camera_orbit": {"yaw_angle_min": -181}"#,
            "minecraft:camera_orbit/yaw_angle_min",
            range("-180", "180"),
        ),
        (
            r#""minecraft:camera_orbit": {"yaw_angle_max": 181}"#,
            "minecraft:camera_orbit/yaw_angle_max",
            range("-180", "180"),
        ),
        (
            r#""minecraft:camera_offset": {"view": [100.5, 0]}"#,
            "minecraft:camera_offset/view/0",
            range("-100", "100"),
        ),
        (
            r#""minecraft:camera_offset": {"entity": [0, 0, -100.5]}"#,
            "minecraft:camera_offset/entity/2",
            range("-100", "100"),
        ),
        (
            r#""minecraft:target": {"rotation_speed": 361}"#,
            "minecraft:target/rotation_speed",
            range("0", "360"),
        ),
        (
            r#""minecraft:target": {"rotation_speed": -1}"#,
            "minecraft:target/rotation_speed",
            range("0", "360"),
        ),
        (
            r#""minecraft:target": {"vertical_rotation_limit": [0, 181]}"#,
            "minecraft:target/vertical_rotation_limit/1",
            range("0", "180"),
        ),
        (
            r#""minecraft:target": {"vertical_rotation_limit": [-1, 0]}"#,
            "minecraft:target/vertical_rotation_limit/0",
            range("0", "180"),
        ),
    ] {
        let d = rejects(entity(&entity_json("minecraft:free", component)));
        assert_eq!(
            errors(&d),
            [finding(
                "core/outside_accepted_range",
                &component_at(path),
                &text
            )],
            "{component}"
        );
    }
}

/// A lower bound only: 0 or more.
#[test]
fn a_negative_smoothing_spring_or_distance_is_refused() {
    for (component, path) in [
        (
            r#""minecraft:camera_avoidance": {"relax_distance_smoothing_spring": -1}"#,
            "minecraft:camera_avoidance/relax_distance_smoothing_spring",
        ),
        (
            r#""minecraft:camera_avoidance": {"distance_constraint_min": -1}"#,
            "minecraft:camera_avoidance/distance_constraint_min",
        ),
        (
            r#""minecraft:camera_orbit": {"azimuth_smoothing_spring": -1}"#,
            "minecraft:camera_orbit/azimuth_smoothing_spring",
        ),
        (
            r#""minecraft:camera_orbit": {"polar_angle_smoothing_spring": -1}"#,
            "minecraft:camera_orbit/polar_angle_smoothing_spring",
        ),
        (
            r#""minecraft:camera_orbit": {"distance_smoothing_spring": -1}"#,
            "minecraft:camera_orbit/distance_smoothing_spring",
        ),
    ] {
        let d = rejects(entity(&entity_json("minecraft:free", component)));
        let found = errors(&d);
        assert_eq!(found.len(), 1, "{component}: {found:?}");
        assert_eq!(
            (found[0].0, found[0].1.clone()),
            ("core/invalid_value", component_at(path)),
            "{component}"
        );
    }
}

/// The ends load; the vertical limit of `minecraft:target` has no order check.
#[test]
fn the_ends_of_every_component_range_load() {
    loads(entity(&entity_json(
        "minecraft:free",
        r#""minecraft:camera_orbit": {"radius": 0.1, "polar_angle_min": 0, "polar_angle_max": 180, "yaw_angle_min": -180, "yaw_angle_max": 180, "azimuth_smoothing_spring": 0},
        "minecraft:camera_offset": {"view": [-100, 100], "entity": [100, -100, 0]},
        "minecraft:target": {"rotation_speed": 360, "vertical_rotation_limit": [180, 0]},
        "minecraft:camera_avoidance": {"distance_constraint_min": 0, "avoidance_rays_horizontal": [{"angle": 30, "weight": 0.5}, {}]}"#,
    )));
    loads(entity(&entity_json(
        "minecraft:free",
        r#""minecraft:camera_orbit": {"radius": 64}, "minecraft:target": {"rotation_speed": 0}"#,
    )));
}
