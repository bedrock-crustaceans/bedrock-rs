//! `rideable`: its values, its seats, the defaults and refused input.

use crate::common::component::*;

/// The 1.26.60 template's `rideable`.
#[test]
fn rideable_reads_its_values() {
    let (components, found) = written_components(&engine("template_1_26_60.json"));
    assert!(quiet(&found), "{found:#?}");
    let rideable = member(&components, "minecraft:rideable");
    assert!(
        has_members(
            &rideable,
            &json(
                r#"{"seat_count": 1, "crouching_skip_interact": true, "family_types": ["player"],
                      "interact_text": "action.interact.ride"}"#
            )
        ),
        "{rideable:?}"
    );
    assert_eq!(
        at(&rideable, "seats/0/position"),
        Some(json("[0.0, 1.7, -0.2]"))
    );
}

/// Vanilla 1.26.60 `cushion.json`'s `rideable`: `dismount_mode: "on_top_center"`,
/// `rotate_rider_by` −90, the seat's other members at their defaults.
#[test]
fn rideable_reads_the_cushion_s_seat() {
    assert_members(
        "1.26.60",
        "minecraft:rideable",
        r#"{"seat_count": 1, "interact_text": "action.interact.ride.cushion",
            "dismount_mode": "on_top_center",
            "seats": [{"position": [0.0, 0.0625, 0.0], "rotate_rider_by": -90}]}"#,
        r#"{"dismount_mode": "on_top_center",
            "seats": [{"position": [0.0, 0.0625, 0.0], "rotate_rider_by": -90,
                       "min_rider_count": 0, "max_rider_count": 0, "lock_rider_rotation": 181}]}"#,
    );
}

#[test]
fn rideable_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_members(
            version,
            "minecraft:rideable",
            &engine("empty.json"),
            r#"{"seat_count": 1, "controlling_seat": 0, "crouching_skip_interact": true,
                "pull_in_entities": false, "rider_can_interact": false, "passenger_max_width": 0,
                "family_types": [], "interact_text": "", "dismount_mode": "default",
                "on_rider_enter_event": "", "on_rider_exit_event": "", "seats": []}"#,
        );
    }
}

/// A seat's defaults: `position` 0, rider counts 0, `rotate_rider_by` 0, `lock_rider_rotation`
/// 181 and no camera members.
#[test]
fn a_seat_reads_its_defaults() {
    let rideable = written("1.26.60", "minecraft:rideable", r#"{"seats": [{}]}"#);
    assert_eq!(
        at(&rideable, "seats/0"),
        Some(json(
            r#"{"position": [0, 0, 0], "min_rider_count": 0, "max_rider_count": 0,
                "rotate_rider_by": 0, "lock_rider_rotation": 181}"#
        ))
    );
}

#[test]
fn an_unknown_dismount_mode_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:rideable",
        r#"{"dismount_mode": "sideways"}"#,
        "dismount_mode",
        "core/invalid_enum_value",
    );
}

/// Below 1.26.60 a single `seats` object is the one seat (vanilla's older files write it so,
/// 708 times in the corpus); a `rotate_rider_by` expression is kept.
#[test]
fn a_lone_seat_object_is_one_seat_below_1_26_60() {
    let found = written(
        "1.26.50",
        "minecraft:rideable",
        r#"{"seat_count": 1, "family_types": ["zombie"],
            "seats": {"position": [0, 1.1, -0.35], "rotate_rider_by": "query.is_baby ? 90 : 0"}}"#,
    );
    assert_eq!(
        at(&found, "seats/0/position"),
        Some(json("[0, 1.1, -0.35]"))
    );
    assert_eq!(
        at(&found, "seats/0/rotate_rider_by"),
        Some(json(r#""query.is_baby ? 90 : 0""#))
    );
}

/// The two seat camera members are optional and bound by `range(1, 64)` and `range(1, 32)` at
/// the typed version (`SeatLimits`): one within its range is read, the other left out.
#[test]
fn a_seat_camera_member_within_its_range_is_read() {
    let found = written(
        "1.26.60",
        "minecraft:rideable",
        r#"{"seats": [{"third_person_camera_radius": 7}]}"#,
    );
    assert_eq!(
        at(&found, "seats/0/third_person_camera_radius"),
        Some(json("7"))
    );
    assert_eq!(at(&found, "seats/0/camera_relax_distance_smoothing"), None);
}

#[test]
fn a_seat_camera_member_outside_its_range_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:rideable",
        r#"{"seats": [{"third_person_camera_radius": 65}]}"#,
        "third_person_camera_radius",
        "core/invalid_value",
    );
    assert_error_at(
        "1.26.60",
        "minecraft:rideable",
        r#"{"seats": [{"camera_relax_distance_smoothing": 0.5}]}"#,
        "camera_relax_distance_smoothing",
        "core/invalid_value",
    );
}
