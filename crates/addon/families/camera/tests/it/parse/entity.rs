//! Reading a camera entity document: components, defaults, and what is refused.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_camera::{CameraEntity, LookMode, PlayerViewMode, Present, RotationSpace};

use crate::common::*;

fn at(path: &str) -> String {
    format!("minecraft:camera_entity/{path}")
}

fn missing(path: &str) -> (&'static str, String, String) {
    finding(
        "core/missing_required_field_worded",
        &at(path),
        "missing required field",
    )
}

#[test]
fn the_camera_entity_document_is_named_camera_entity() {
    assert_eq!(<CameraEntity as Content>::NAME, "camera entity");
}

#[test]
fn the_free_camera_takes_the_constructor_defaults_for_absent_members() {
    let free = loads(entity(&vanilla_entity("free")));
    let target = free.components.target.as_ref().unwrap();
    assert_eq!(target.tracking_radius, None);
    assert_eq!(target.tracking_radius(), 50.0);
    assert_eq!(target.rotation_speed(), 0.0);
    assert!(!target.snap_to_target() && !target.continue_targeting());
    assert_eq!(target.horizontal_rotation_limit, Some([0.0, 360.0]));
    assert_eq!(target.vertical_rotation_limit, Some([0.0, 180.0]));
    assert_eq!(free.components.stationary_camera.unwrap().pos, None);
    assert_eq!(free.components.extend_player_rendering, Some(Present {}));
    assert_eq!(free.components.camera_first_person, None);
}

#[test]
fn the_first_person_camera_takes_the_constructor_defaults_for_absent_members() {
    let first = loads(entity(&vanilla_entity("first_person")));
    let camera = first.components.camera.as_ref().unwrap();
    assert_eq!(camera.field_of_view, Some(66.0));
    assert_eq!(camera.near_clipping_plane, None);
    assert_eq!(camera.near_clipping_plane(), 0.025);
    assert_eq!(camera.far_clipping_plane(), 2500.0);
    let look = first.components.camera_direct_look.as_ref().unwrap();
    assert_eq!((look.pitch_min(), look.pitch_max()), (-89.9, 89.9));
    assert_eq!(
        first
            .components
            .camera_perspective_option
            .unwrap()
            .view_mode,
        PlayerViewMode::FirstPerson
    );
    assert_eq!(
        first
            .components
            .update_player_from_camera
            .unwrap()
            .look_mode,
        None
    );
}

#[test]
fn every_component_default_is_the_schemas() {
    let document = loads(entity(&entity_json(
        "ex:all",
        r#""minecraft:camera_avoidance": {}, "minecraft:camera": {"field_of_view": 80},
        "minecraft:camera_direct_look": {}, "minecraft:camera_fly_move": {},
        "minecraft:camera_orbit": {}, "minecraft:camera_shake": {}, "minecraft:target": {},
        "minecraft:camera_third_person_boom": {"rotation_space": "world"},
        "minecraft:update_player_from_camera": {"look_mode": "at_camera"},
        "minecraft:camera_attach_to_player": {"locator": "head"},
        "minecraft:camera_perspective_option": {"view_mode": "third_person_front"}"#,
    )));
    let c = &document.components;
    let avoidance = c.camera_avoidance.as_ref().unwrap();
    assert_eq!(
        (
            avoidance.relax_distance_smoothing_spring(),
            avoidance.distance_constraint_min()
        ),
        (4.0, 0.0)
    );
    let look = c.camera_direct_look.as_ref().unwrap();
    assert_eq!((look.pitch_min(), look.pitch_max()), (-90.0, 90.0));
    let fly = c.camera_fly_move.as_ref().unwrap();
    assert_eq!((fly.speed(), fly.sprint_speed), (1.0, None));
    let orbit = c.camera_orbit.as_ref().unwrap();
    assert_eq!(
        (
            orbit.azimuth_smoothing_spring(),
            orbit.polar_angle_smoothing_spring(),
            orbit.distance_smoothing_spring(),
            orbit.radius(),
            orbit.polar_angle_min(),
            orbit.polar_angle_max(),
            orbit.yaw_angle_min(),
            orbit.yaw_angle_max(),
            orbit.invert_x_input(),
            orbit.invert_y_input()
        ),
        (4.0, 4.0, 4.0, 1.0, 5.0, 65.0, -180.0, 180.0, false, false)
    );
    let shake = c.camera_shake.as_ref().unwrap();
    assert_eq!(
        (
            shake.frequency(),
            shake.amplitude(),
            shake.noise_multiplier()
        ),
        (0.0, 0.0, 0.0)
    );
    assert_eq!(RotationSpace::default(), RotationSpace::Local);
    assert_eq!(LookMode::default(), LookMode::AlongCamera);
}

#[test]
fn the_enum_and_string_components_read_their_values() {
    let document = loads(entity(&entity_json(
        "ex:all",
        r#""minecraft:camera_third_person_boom": {"rotation_space": "world"},
        "minecraft:update_player_from_camera": {"look_mode": "at_camera"},
        "minecraft:camera_attach_to_player": {"locator": "head"},
        "minecraft:camera_perspective_option": {"view_mode": "third_person_front"}"#,
    )));
    let c = &document.components;
    assert_eq!(
        c.camera_third_person_boom.unwrap().rotation_space,
        Some(RotationSpace::World)
    );
    assert_eq!(
        c.update_player_from_camera.unwrap().look_mode,
        Some(LookMode::AtCamera)
    );
    assert_eq!(
        c.camera_attach_to_player
            .as_ref()
            .unwrap()
            .locator
            .as_ref()
            .unwrap(),
        "head"
    );
    assert_eq!(
        c.camera_perspective_option.unwrap().view_mode,
        PlayerViewMode::ThirdPersonFront
    );
}

#[test]
fn a_camera_component_without_a_field_of_view_is_refused() {
    let d = rejects(entity(&entity_json(
        "minecraft:free",
        r#""minecraft:camera": {}"#,
    )));
    assert_eq!(
        errors(&d),
        [missing("components/minecraft:camera/field_of_view")]
    );
}

#[test]
fn a_perspective_option_without_a_view_mode_is_refused() {
    let d = rejects(entity(&entity_json(
        "minecraft:free",
        r#""minecraft:camera_perspective_option": {}"#,
    )));
    assert_eq!(
        errors(&d),
        [missing(
            "components/minecraft:camera_perspective_option/view_mode"
        )]
    );
}

#[test]
fn a_camera_entity_without_description_and_components_is_refused() {
    let d = rejects(entity(
        r#"{"format_version": "1.26.10", "minecraft:camera_entity": {}}"#,
    ));
    assert_eq!(errors(&d), [missing("description"), missing("components")]);
}

#[test]
fn a_camera_entity_description_without_an_identifier_is_refused() {
    let d = rejects(entity(
        r#"{"format_version": "1.26.10", "minecraft:camera_entity": {"description": {}, "components": {}}}"#,
    ));
    assert_eq!(errors(&d), [missing("description/identifier")]);
}

#[test]
fn a_third_root_member_of_a_camera_entity_fails_the_envelope() {
    let text = entity_json("minecraft:free", "").replacen('{', r#"{"extra": 1, "#, 1);
    assert_eq!(
        errors(&rejects(entity(&text)))[0].0,
        "core/document_member_count"
    );
}

#[test]
fn an_enum_component_member_outside_its_names_is_an_invalid_enum_value() {
    for (component, path) in [
        (
            r#""minecraft:camera_perspective_option": {"view_mode": "second_person"}"#,
            "minecraft:camera_perspective_option/view_mode",
        ),
        (
            r#""minecraft:camera_third_person_boom": {"rotation_space": "screen"}"#,
            "minecraft:camera_third_person_boom/rotation_space",
        ),
        (
            r#""minecraft:update_player_from_camera": {"look_mode": "away"}"#,
            "minecraft:update_player_from_camera/look_mode",
        ),
    ] {
        let d = rejects(entity(&entity_json("minecraft:free", component)));
        assert_eq!(errors(&d).len(), 1, "{component}");
        assert_eq!(
            (errors(&d)[0].0, errors(&d)[0].1.clone()),
            ("core/invalid_enum_value", at(&format!("components/{path}")))
        );
    }
}

#[test]
fn an_unknown_component_is_refused() {
    let d = rejects(entity(&entity_json(
        "minecraft:free",
        r#""minecraft:camera_zoom": {}"#,
    )));
    assert_eq!(errors(&d).len(), 1);
    assert_eq!(
        (errors(&d)[0].0, errors(&d)[0].1.clone()),
        (
            "core/unrecognized_component",
            at("components/minecraft:camera_zoom")
        )
    );
}

#[test]
fn an_unknown_member_of_a_component_is_refused() {
    let d = rejects(entity(&entity_json(
        "minecraft:free",
        r#""minecraft:camera_first_person": {"fov": 1}"#,
    )));
    assert_eq!(errors(&d)[0].0, "core/unrecognized_field_worded");
}
