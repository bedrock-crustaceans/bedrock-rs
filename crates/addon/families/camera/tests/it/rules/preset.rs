//! The findings of one preset file: ranges, vector limits and the lines the game logs and goes
//! on from.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_camera::VANILLA_CAMERAS;

use crate::common::*;

#[test]
fn values_outside_their_ranges_drop_the_preset() {
    let at = |key: &str| format!("minecraft:camera_preset/{key}");
    for (members, path, text) in [
        (r#""rot_x": 90.5"#, at("rot_x"), range("-90", "90")),
        (r#""rot_x": -90.5"#, at("rot_x"), range("-90", "90")),
        (
            r#""rotation_speed": -0.5"#,
            at("rotation_speed"),
            range("0", "360"),
        ),
        (
            r#""rotation_speed": 360.5"#,
            at("rotation_speed"),
            range("0", "360"),
        ),
        (
            r#""view_offset": [64.5, 0]"#,
            at("view_offset/0"),
            range("-64", "64"),
        ),
        (
            r#""view_offset": [0, -64.5]"#,
            at("view_offset/1"),
            range("-64", "64"),
        ),
        (r#""radius": 0.09"#, at("radius"), range("0.100000", "64")),
        (r#""radius": 64.01"#, at("radius"), range("0.100000", "64")),
        (
            r#""yaw_limits_min": -180.5"#,
            at("yaw_limits_min"),
            range("-180", "179.900000"),
        ),
        (
            r#""yaw_limits_min": 180"#,
            at("yaw_limits_min"),
            range("-180", "179.900000"),
        ),
        (
            r#""yaw_limits_max": -180"#,
            at("yaw_limits_max"),
            range("-179.900000", "180"),
        ),
        (
            r#""yaw_limits_max": 180.5"#,
            at("yaw_limits_max"),
            range("-179.900000", "180"),
        ),
    ] {
        assert_eq!(
            preset_errors(members),
            [finding("core/outside_accepted_range", &path, &text)],
            "{members}"
        );
    }
}

#[test]
fn the_ends_of_every_range_load() {
    for members in [
        r#""rot_x": 90"#,
        r#""rot_x": -90"#,
        r#""rotation_speed": 0"#,
        r#""rotation_speed": 360"#,
        r#""view_offset": [64, -64]"#,
        r#""radius": 0.1"#,
        r#""radius": 64"#,
        r#""yaw_limits_min": -180"#,
        r#""yaw_limits_min": 179.9"#,
        r#""yaw_limits_max": -179.9"#,
        r#""yaw_limits_max": 180"#,
        // `rot_y` and `tracking_radius` have no constraint.
        r#""rot_y": 100000, "tracking_radius": -5"#,
    ] {
        assert_preset_accepted(members);
    }
}

/// A coerced value still meets the bind constraints: `radius: false` is 0, below 0.1.
#[test]
fn a_coerced_value_is_checked_against_its_range() {
    let found = preset_errors(r#""radius": false"#);
    assert_eq!(
        found,
        [finding(
            "core/outside_accepted_range",
            "minecraft:camera_preset/radius",
            &range("0.100000", "64")
        )]
    );
}

const VERTICAL: &str = "minecraft:camera_preset/vertical_rotation_limit";

#[test]
fn equal_vertical_limits_are_refused() {
    assert_eq!(
        preset_errors(r#""vertical_rotation_limit": [90, 90]"#),
        [finding(
            "camera/vector_equal",
            VERTICAL,
            "Vector's elements cannot equal each other!"
        )]
    );
}

#[test]
fn a_descending_vertical_limit_is_refused() {
    assert_eq!(
        preset_errors(r#""vertical_rotation_limit": [120, 45]"#),
        [finding(
            "camera/vector_order",
            VERTICAL,
            "Vector's x must be less than y!"
        )]
    );
}

#[test]
fn a_vertical_limit_element_outside_0_to_180_is_refused() {
    assert_eq!(
        preset_errors(r#""vertical_rotation_limit": [0, 190]"#),
        [finding(
            "core/outside_accepted_range",
            &format!("{VERTICAL}/1"),
            &range("0", "180")
        )]
    );
    assert_eq!(
        preset_errors(r#""vertical_rotation_limit": [-1, 90]"#),
        [finding(
            "core/outside_accepted_range",
            &format!("{VERTICAL}/0"),
            &range("0", "180")
        )]
    );
}

#[test]
fn the_vertical_limit_is_ordered_not_summed() {
    // 45 + 120 is 165, and 100 + 180 is 280: there is no sum rule.
    assert_preset_accepted(r#""vertical_rotation_limit": [45, 120]"#);
    assert_preset_accepted(r#""vertical_rotation_limit": [100, 180]"#);
    assert_preset_accepted(r#""vertical_rotation_limit": [0, 0.5]"#);
}

const HORIZONTAL: &str = "minecraft:camera_preset/horizontal_rotation_limit";

#[test]
fn a_horizontal_limit_summing_over_360_is_refused() {
    let total = "Vector elements added together cannot be greater than the defined constraint!";
    for members in [
        r#""horizontal_rotation_limit": [200, 200]"#,
        r#""horizontal_rotation_limit": [0.5, 360]"#,
        r#""horizontal_rotation_limit": [180.125, 180]"#,
    ] {
        assert_eq!(
            preset_errors(members),
            [finding("camera/vector_total", HORIZONTAL, total)],
            "{members}"
        );
    }
}

#[test]
fn a_horizontal_limit_element_outside_0_to_360_is_refused() {
    assert_eq!(
        preset_errors(r#""horizontal_rotation_limit": [361, 0]"#),
        [finding(
            "core/outside_accepted_range",
            &format!("{HORIZONTAL}/0"),
            &range("0", "360")
        )]
    );
    assert_eq!(
        preset_errors(r#""horizontal_rotation_limit": [0, -1]"#),
        [finding(
            "core/outside_accepted_range",
            &format!("{HORIZONTAL}/1"),
            &range("0", "360")
        )]
    );
}

#[test]
fn a_horizontal_limit_summing_to_at_most_360_loads() {
    assert_preset_accepted(r#""horizontal_rotation_limit": [45, 30]"#);
    assert_preset_accepted(r#""horizontal_rotation_limit": [0, 360]"#);
}

#[test]
fn equal_and_descending_horizontal_limits_are_not_refused() {
    // Equal components and a descending pair are the vertical limit's rules only.
    assert_preset_accepted(r#""horizontal_rotation_limit": [90, 90]"#);
    assert_preset_accepted(r#""horizontal_rotation_limit": [120, 45]"#);
}

#[test]
fn an_entity_offset_element_outside_its_range_is_refused() {
    let at = "minecraft:camera_preset/entity_offset";
    for (members, index) in [
        (r#""entity_offset": [0, 65, 0]"#, 1),
        (r#""entity_offset": [-64.5, 0, 0]"#, 0),
        (r#""entity_offset": [0, 0, 64.5]"#, 2),
    ] {
        assert_eq!(
            preset_errors(members),
            [finding(
                "core/outside_accepted_range",
                &format!("{at}/{index}"),
                &range("-64", "64")
            )],
            "{members}"
        );
    }
}

#[test]
fn entity_offset_elements_inside_their_range_load() {
    assert_preset_accepted(r#""entity_offset": [0, 5, 0]"#);
    assert_preset_accepted(r#""entity_offset": [-64, 64, 64]"#);
}

/// The game logs the line at level 3 while setting up presets and goes on with the next
/// preset, the preset not set up and the document kept in `CameraPresets`. We keep the
/// document and report the line as an error that does not discard it.
#[test]
fn a_custom_preset_without_inherit_from_is_kept_with_an_error() {
    const TEXT: &str =
        "Could not set up Camera Preset with name 'ex:a'. Are you missing 'inherit_from'?";
    for members in [
        r#""identifier": "ex:a""#,
        r#""identifier": "ex:a", "inherit_from": """#,
    ] {
        let document = loads(preset(&preset_json("1.19.50", members)));
        assert!(document.diagnostics().iter().all(|f| f.kept), "{members}");
        assert_eq!(
            errors(document.diagnostics()),
            [finding(
                "camera/missing_inherit",
                "minecraft:camera_preset/inherit_from",
                TEXT
            )],
            "{members}"
        );
    }
}

#[test]
fn a_preset_with_a_parent_has_no_missing_inherit_error() {
    let document = loads(preset(&preset_with("1.19.50", r#""pos_x": 1"#)));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_preset_named_like_a_vanilla_camera_needs_no_parent() {
    for name in [
        "minecraft:free",
        "minecraft:follow_orbit",
        "minecraft:fixed_boom",
        "minecraft:third_person",
        "minecraft:third_person_front",
        "minecraft:first_person",
        "minecraft:death_camera",
    ] {
        let document = loads(preset(&preset_json(
            "1.19.50",
            &format!(r#""identifier": "{name}""#),
        )));
        assert!(document.diagnostics().is_empty(), "{name}");
    }
}

/// New in 1.26.60: the game logs "Preset %s cannot change the starting rotation of a vanilla
/// camera" (level 3) for a preset named like a vanilla camera that sets `starting_rot`, ignores
/// the value and keeps the preset. The log needs a camera entity with a third-person boom,
/// which none of the four vanilla cameras has, so the game is silent for real data. We report
/// it at load, as an information.
#[test]
fn a_vanilla_camera_s_starting_rotation_is_kept_with_an_information() {
    for name in VANILLA_CAMERAS {
        let document = loads(preset(&preset_json(
            "1.26.50",
            &format!(r#""identifier": "{name}", "starting_rot": [10, 20]"#),
        )));
        assert_eq!(
            infos(document.diagnostics()),
            [finding(
                "camera/vanilla_starting_rot",
                "minecraft:camera_preset/starting_rot",
                &format!("Preset {name} cannot change the starting rotation of a vanilla camera")
            )],
            "{name}"
        );
        assert_eq!(document.starting_rot, Some(pair(10.0, 20.0)));
    }
}

#[test]
fn a_starting_rotation_of_another_preset_or_a_vanilla_camera_without_one_has_no_finding() {
    for members in [
        r#""identifier": "ex:a", "inherit_from": "minecraft:follow_orbit", "starting_rot": [10, 20]"#,
        r#""identifier": "minecraft:free", "starting_rot": [10, 20]"#,
        r#""identifier": "minecraft:third_person", "pos_x": 1"#,
    ] {
        let document = loads(preset(&preset_json("1.26.50", members)));
        assert!(
            document.diagnostics().is_empty(),
            "{members}: {:#?}",
            document.diagnostics()
        );
    }
}

/// The game logs the line at level 3 when applying preset values and goes on with the preset.
/// We keep the document and report an error that does not discard it.
#[test]
fn yaw_limits_out_of_order_are_kept_with_an_error() {
    const TEXT: &str = "Yaw limit min must be smaller than the yaw limit's max for preset ex:a!";
    let document = loads(preset(&preset_with(
        "1.19.50",
        r#""yaw_limits_min": 10, "yaw_limits_max": -10"#,
    )));
    assert_eq!(
        errors(document.diagnostics()),
        [finding(
            "camera/yaw_order",
            "minecraft:camera_preset/yaw_limits_min",
            TEXT
        )]
    );
    assert!(document.diagnostics().iter().all(|f| f.kept));
    assert_eq!(document.identifier.as_str(), "ex:a");
}

/// The game logs only when the limit is exceeded: equal limits, ordered limits and a lone
/// limit say nothing.
#[test]
fn yaw_limits_in_order_equal_or_alone_say_nothing() {
    for limits in [
        r#""yaw_limits_min": -10, "yaw_limits_max": 10"#,
        r#""yaw_limits_min": 10"#,
        r#""yaw_limits_max": -10"#,
        r#""yaw_limits_min": 5, "yaw_limits_max": 5"#,
    ] {
        let document = loads(preset(&preset_with("1.19.50", limits)));
        assert!(
            document.diagnostics().is_empty(),
            "{limits}: {:#?}",
            document.diagnostics()
        );
    }
}

/// Below 1.26.50 the game's legacy preset parser reads with the non-strict schema reader: a
/// bool member takes a number and a float member, the elements of the float pairs and triples
/// included, takes `true` / `false` as 1 / 0. Each such place carries an information, since
/// the write-back writes the member's own type there.
#[test]
fn each_coerced_place_carries_an_information() {
    for version in ["1.19.50", "1.21.60", "1.26.49"] {
        let document = loads(preset(&preset_with(version, COERCING_MEMBERS)));
        let d = document.diagnostics();
        assert!(
            d.iter().all(|f| f.severity == Severity::Info),
            "{version}: {d:#?}"
        );
        let places: Vec<String> = d
            .iter()
            .filter(|f| f.code.id() == "core/value_rewritten")
            .map(|f| f.location.json_path.to_string())
            .collect();
        let expected: Vec<String> = COERCED_PLACES
            .iter()
            .map(|path| format!("minecraft:camera_preset/{path}"))
            .collect();
        assert_eq!(places, expected, "{version}");
    }
}
