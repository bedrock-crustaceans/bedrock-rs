//! Reading a preset file into a `CameraPreset`: its members, its enums, and what is refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::{AimAssistPresetId, CameraPresetId};
use bedrock_addon_family_camera::{
    AudioListener, CameraPreset, ControlScheme, PresetAimAssist, TargetMode,
};

use crate::common::*;

#[test]
fn the_documented_1_19_50_example_reads_without_a_finding() {
    // The creator docs' 1.19.50 example preset.
    let document = loads(preset(
        r#"{
  "format_version": "1.19.50",
  "minecraft:camera_preset": {
    "identifier": "example:example_free",
    "inherit_from": "minecraft:free",
    "pos_x": 30,
    "pos_y": 90,
    "pos_z": -20,
    "rot_x": 10,
    "rot_y": 40
  }
}"#,
    ));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let mut expected = CameraPreset::new(CameraPresetId::parse("example:example_free"));
    expected.inherit_from = Some(CameraPresetId::parse("minecraft:free"));
    expected.pos_x = Some(30.0);
    expected.pos_y = Some(90.0);
    expected.pos_z = Some(-20.0);
    expected.rot_x = Some(10.0);
    expected.rot_y = Some(40.0);
    // The step sets the flag.
    expected.apply_inherited_starting_rotation = true;
    assert_eq!(document.value(), &expected);
}

#[test]
fn every_member_of_a_1_19_50_preset_reads_into_its_field() {
    let document = loads(preset(&preset_json("1.19.50", EVERY_PRESET_MEMBER)));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let mut expected = CameraPreset::new(CameraPresetId::parse("ex:all"));
    expected.inherit_from = Some(CameraPresetId::parse("minecraft:follow_orbit"));
    expected.pos_x = Some(1.0);
    expected.pos_y = Some(2.5);
    expected.pos_z = Some(-3.0);
    expected.rot_x = Some(-45.0);
    expected.rot_y = Some(720.0);
    expected.rotation_speed = Some(180.0);
    expected.snap_to_target = Some(true);
    expected.horizontal_rotation_limit = Some(pair(10.0, 20.0));
    expected.vertical_rotation_limit = Some(pair(30.0, 60.0));
    expected.continue_targeting = Some(false);
    expected.tracking_radius = Some(25.0);
    expected.view_offset = Some(pair(1.0, -1.0));
    expected.entity_offset = Some([0.5, 1.5, -2.0]);
    expected.radius = Some(12.0);
    expected.yaw_limits_min = Some(-90.0);
    expected.yaw_limits_max = Some(90.0);
    expected.listener = Some(AudioListener::Player);
    expected.player_effects = Some(true);
    expected.aim_assist = Some(PresetAimAssist {
        preset: Some(AimAssistPresetId::parse("ex:aa")),
        target_mode: Some(TargetMode::Distance),
        angle: Some(pair(40.0, 30.0)),
        distance: Some(8.0),
    });
    expected.control_scheme = Some(ControlScheme::CameraRelativeStrafe);
    expected.apply_inherited_starting_rotation = true;
    assert_eq!(document.value(), &expected);
}

#[test]
fn every_control_scheme_name_is_read() {
    for (name, scheme) in [
        (
            "locked_player_relative_strafe",
            ControlScheme::LockedPlayerRelativeStrafe,
        ),
        ("camera_relative", ControlScheme::CameraRelative),
        (
            "camera_relative_strafe",
            ControlScheme::CameraRelativeStrafe,
        ),
        ("player_relative", ControlScheme::PlayerRelative),
        (
            "player_relative_strafe",
            ControlScheme::PlayerRelativeStrafe,
        ),
    ] {
        let document = loads(preset(&preset_with(
            "1.19.50",
            &format!(r#""control_scheme": "{name}""#),
        )));
        assert_eq!(document.control_scheme, Some(scheme));
    }
}

#[test]
fn the_camera_listener_and_the_angle_target_mode_are_read() {
    let document = loads(preset(&preset_with(
        "1.19.50",
        r#""listener": "camera", "aim_assist": {"target_mode": "angle"}"#,
    )));
    assert_eq!(document.listener, Some(AudioListener::Camera));
    assert_eq!(
        document.aim_assist.as_ref().unwrap().target_mode,
        Some(TargetMode::Angle)
    );
}

#[test]
fn a_name_outside_an_enum_is_an_invalid_enum_value() {
    for (members, path) in [
        (r#""listener": "speaker""#, "listener"),
        (r#""control_scheme": "tank""#, "control_scheme"),
        (
            r#""aim_assist": {"target_mode": "nearest"}"#,
            "aim_assist/target_mode",
        ),
    ] {
        let found = preset_errors(members);
        assert_eq!(found.len(), 1, "{members}: {found:?}");
        assert_eq!(found[0].0, "core/invalid_enum_value", "{members}");
        assert_eq!(found[0].1, format!("minecraft:camera_preset/{path}"));
    }
}

#[test]
fn a_preset_without_an_identifier_is_refused() {
    let d = rejects(preset(&preset_json("1.19.50", r#""pos_x": 1"#)));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/missing_required_field_worded",
                "minecraft:camera_preset/identifier",
                "missing required field"
            ),
            failed_presets()
        ]
    );
}

#[test]
fn an_identifier_or_parent_without_a_namespace_and_a_name_is_refused() {
    const IDENTIFIER: &str = "Identifier requires a namespace and name separated by a ':' and each must have at least one alphanumeric or underscore character.";
    for (members, path) in [
        (r#""identifier": "nonamespace""#, "identifier"),
        (r#""identifier": "a:b:c""#, "identifier"),
        (r#""identifier": "ex:with-dash""#, "identifier"),
        (r#""identifier": ":name""#, "identifier"),
        (r#""identifier": "ex:""#, "identifier"),
        (
            r#""identifier": "ex:a", "inherit_from": "free""#,
            "inherit_from",
        ),
    ] {
        let d = rejects(preset(&preset_json("1.19.50", members)));
        assert_eq!(
            errors(&d),
            [
                finding(
                    "camera/identifier",
                    &format!("minecraft:camera_preset/{path}"),
                    IDENTIFIER
                ),
                failed_presets()
            ],
            "{members}"
        );
    }
}

#[test]
fn a_mixed_case_identifier_and_an_empty_parent_load() {
    // `^(\w+:\w+)?$` takes the empty string, and so does vanilla.
    loads(preset(&preset_json(
        "1.19.50",
        r#""identifier": "Ex_1:Name_2", "inherit_from": """#,
    )));
}

#[test]
fn a_value_of_the_wrong_json_type_drops_the_preset() {
    for (members, path) in [
        (r#""radius": "5""#, "radius"),
        (r#""radius": null"#, "radius"),
        (r#""snap_to_target": "true""#, "snap_to_target"),
        (r#""snap_to_target": null"#, "snap_to_target"),
        (r#""pos_x": "1""#, "pos_x"),
        (r#""listener": 0"#, "listener"),
        (r#""listener": true"#, "listener"),
        (r#""control_scheme": 1"#, "control_scheme"),
        (r#""inherit_from": 1"#, "inherit_from"),
        (r#""view_offset": [1]"#, "view_offset"),
        (r#""view_offset": [1, 2, 3]"#, "view_offset"),
        (r#""view_offset": [1, "2"]"#, "view_offset/1"),
        (r#""entity_offset": [1, 2]"#, "entity_offset"),
        (r#""aim_assist": []"#, "aim_assist"),
        (r#""aim_assist": {"distance": "8"}"#, "aim_assist/distance"),
        (r#""aim_assist": {"preset": 1}"#, "aim_assist/preset"),
        (
            r#""aim_assist": {"target_mode": true}"#,
            "aim_assist/target_mode",
        ),
    ] {
        let found = preset_errors(members);
        assert_eq!(found.len(), 1, "{members}: {found:?}");
        // A non-object `aim_assist` is the object-expected finding; every other member is a
        // plain wrong type.
        let code = if members == r#""aim_assist": []"# {
            "core/expected_object"
        } else {
            "core/invalid_type"
        };
        assert_eq!(found[0].0, code, "{members}");
        assert_eq!(found[0].1, format!("minecraft:camera_preset/{path}"));
    }
}

/// A number no `f32` holds in an element of a fixed array is reported at that element, and its
/// span is the element's text.
#[test]
fn a_bad_element_of_a_fixed_array_is_reported_at_its_index() {
    for (members, path, token) in [
        (r#""view_offset": [1, 1e40]"#, "view_offset/1", "1e40"),
        (r#""view_offset": [1e40, 1]"#, "view_offset/0", "1e40"),
        (
            r#""entity_offset": [0, 1, -1e40]"#,
            "entity_offset/2",
            "-1e40",
        ),
    ] {
        let text = preset_with("1.21.50", members);
        let d = rejects(preset(&text));
        let found: Vec<_> = d
            .at_least(Severity::Error)
            .filter(|f| f.code.id() != "camera/failed_presets")
            .collect();
        assert_eq!(found.len(), 1, "{members}: {found:#?}");
        assert_eq!(
            found[0].location.json_path.to_string(),
            format!("minecraft:camera_preset/{path}"),
            "{members}"
        );
        let span = found[0].location.span.expect("a span");
        let start = span.offset as usize;
        assert_eq!(&text[start..start + span.len as usize], token, "{members}");
    }
}

#[test]
fn an_unknown_member_drops_the_preset_at_both_slices() {
    for version in ["1.19.50", "1.21.60"] {
        let d = rejects(preset(&preset_with(version, r#""unexpected_field": 1.5"#)));
        assert_eq!(
            errors(&d),
            [finding(
                "core/unrecognized_field_worded",
                "minecraft:camera_preset/unexpected_field",
                UNRECOGNIZED
            )],
            "{version}"
        );
    }
}

#[test]
fn an_unknown_member_of_aim_assist_drops_the_preset() {
    let d = rejects(preset(&preset_with(
        "1.21.60",
        r#""aim_assist": {"preset": "ex:aa", "strength": 1}"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "minecraft:camera_preset/aim_assist/strength",
            UNRECOGNIZED
        )]
    );
}

/// The game's docs name `starting_rot_x` and `starting_rot_y`; its schema has neither.
#[test]
fn the_docs_starting_rot_x_and_y_are_unknown_members() {
    let d = rejects(preset(&preset_json(
        "1.19.50",
        r#""identifier": "minecraft:follow_orbit", "starting_rot_x": 10, "starting_rot_y": 10"#,
    )));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/unrecognized_field_worded",
                "minecraft:camera_preset/starting_rot_x",
                UNRECOGNIZED
            ),
            finding(
                "core/unrecognized_field_worded",
                "minecraft:camera_preset/starting_rot_y",
                UNRECOGNIZED
            )
        ]
    );
}

/// The 1.26.50 preset schema binds `starting_rot` only; "apply inherited starting rotation" is
/// a member of the network packet, not a JSON key. A preset that writes it is dropped at every
/// version with "Unrecognized field on camera preset!" and nothing else.
#[test]
fn apply_inherited_starting_rotation_is_an_unknown_member_at_every_version() {
    for version in ["1.19.50", "1.26.49", "1.26.50", "1.26.60"] {
        let d = rejects(preset(&preset_with(
            version,
            r#""apply_inherited_starting_rotation": true"#,
        )));
        assert_eq!(
            errors(&d),
            [finding(
                "core/unrecognized_field_worded",
                "minecraft:camera_preset/apply_inherited_starting_rotation",
                UNRECOGNIZED
            )],
            "{version}"
        );
    }
}

#[test]
fn a_starting_rot_of_one_number_is_refused() {
    let d = rejects(preset(&preset_with("1.26.50", r#""starting_rot": [10]"#)));
    assert_eq!(errors(&d)[0].0, "core/invalid_type");
}

#[test]
fn a_member_called_extra_is_an_unknown_member_like_any_other() {
    // A typed reader binds a skipped field by name: no struct here has one, so a member
    // called `extra` is an unknown member like any other.
    let d = rejects(preset(&preset_with("1.21.60", r#""extra": {"a": 1}"#)));
    assert_eq!(errors(&d)[0].1, "minecraft:camera_preset/extra");
}

#[test]
fn a_third_root_member_of_a_preset_is_an_unknown_member() {
    let d = rejects(preset(&format!(
        r#"{{"format_version": "1.21.60", {PRESET_PAYLOAD}, "extra": 1}}"#
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "extra",
            "Unrecognized field on camera preset!"
        )]
    );
}

#[test]
fn a_preset_without_its_payload_misses_a_required_member() {
    let d = rejects(preset(r#"{"format_version": "1.21.60"}"#));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/missing_required_field_worded",
                "minecraft:camera_preset",
                "missing required field"
            ),
            failed_presets()
        ]
    );
}

#[test]
fn the_last_of_two_equal_members_is_the_value_read() {
    // The last of two members of one key is the member (the envelope's rule), for the shape
    // check, the constraints and the typed value alike.
    let document = loads(preset(&preset_with(
        "1.21.60",
        r#""radius": 100, "radius": 5, "listener": 7, "listener": "player""#,
    )));
    assert_eq!(document.radius, Some(5.0));
    assert_eq!(document.listener, Some(AudioListener::Player));
}

#[test]
fn the_last_of_two_equal_members_is_the_value_checked() {
    // A good first value does not save a bad last one.
    assert_eq!(
        preset_errors(r#""radius": 5, "radius": 100"#),
        [finding(
            "core/outside_accepted_range",
            "minecraft:camera_preset/radius",
            &range("0.100000", "64")
        )]
    );
    let found = preset_errors(r#""radius": 5, "radius": "far""#);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "core/invalid_type");
}

#[test]
fn an_unknown_member_written_twice_is_one_unknown_member() {
    let d = rejects(preset(&preset_with("1.21.60", r#""zoom": 1, "zoom": 2"#)));
    assert_eq!(errors(&d).len(), 1, "{d:#?}");
}

#[test]
fn the_last_of_two_payloads_at_the_root_is_the_preset() {
    let text = r#"{"format_version": "1.21.60",
        "minecraft:camera_preset": {"identifier": "ex:first", "bogus": 1},
        "minecraft:camera_preset": {"identifier": "ex:last", "inherit_from": "minecraft:free"}}"#;
    let document = loads(preset(text));
    assert_eq!(document.identifier.as_str(), "ex:last");
}

#[test]
fn the_last_of_two_payloads_at_the_root_is_the_one_refused() {
    let text = r#"{"format_version": "1.21.60",
        "minecraft:camera_preset": {"identifier": "ex:first", "inherit_from": "minecraft:free"},
        "minecraft:camera_preset": {"identifier": "ex:last", "bogus": 1}}"#;
    let d = rejects(preset(text));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "minecraft:camera_preset/bogus",
            UNRECOGNIZED
        )]
    );
}

#[test]
fn an_error_only_the_typed_parse_finds_is_reported_the_same_beside_a_duplicate_member() {
    // The second read's own failure is the finding, with the code, path and message
    // the document gives without the duplicate, and a span on the failing value in the file.
    for (duplicate, bad, code, path, written) in [
        (
            r#""radius": 1, "radius": 5"#,
            r#""listener": "nobody""#,
            "core/invalid_enum_value",
            "listener",
            r#""nobody""#,
        ),
        (
            r#""radius": 1, "radius": 5"#,
            r#""aim_assist": {"target_mode": "nearest"}"#,
            "core/invalid_enum_value",
            "aim_assist/target_mode",
            r#""nearest""#,
        ),
        (
            r#""rot_y": 1, "rot_y": 2"#,
            r#""pos_x": 1e40"#,
            "core/invalid_type",
            "pos_x",
            "1e40",
        ),
        (
            r#""pos_y": 0, "pos_y": 0"#,
            r#""control_scheme": "tank""#,
            "core/invalid_enum_value",
            "control_scheme",
            r#""tank""#,
        ),
    ] {
        for version in ["1.21.60", "1.26.50"] {
            let plain = rejects(preset(&preset_with(version, bad)));
            for members in [format!("{duplicate}, {bad}"), format!("{bad}, {duplicate}")] {
                let text = preset_with(version, &members);
                let doubled = rejects(preset(&text));
                assert_eq!(errors(&doubled), errors(&plain), "{members} at {version}");
                let first = doubled.iter().next().unwrap();
                assert_eq!(first.code.id(), code, "{members}");
                assert_eq!(
                    first.location.json_path.to_string(),
                    format!("minecraft:camera_preset/{path}")
                );
                let span = first.location.span.expect("a span in the file");
                let (start, end) = (span.offset as usize, (span.offset + span.len) as usize);
                assert_eq!(&text[start..end], written, "{members}");
            }
        }
    }
}

#[test]
fn the_last_of_two_members_of_a_bad_enum_is_the_one_judged() {
    // A duplicate inside the object that holds the bad member, and the bad member itself
    // written twice: the last value is the one judged.
    let text = preset_with(
        "1.21.60",
        r#""aim_assist": {"distance": 1, "distance": 2, "target_mode": "angle", "target_mode": "nearest"}"#,
    );
    let d = rejects(preset(&text));
    let first = d.iter().next().unwrap();
    assert_eq!(first.code.id(), "core/invalid_enum_value");
    assert_eq!(
        first.location.json_path.to_string(),
        "minecraft:camera_preset/aim_assist/target_mode"
    );
    let span = first.location.span.unwrap();
    assert_eq!(
        &text[span.offset as usize..(span.offset + span.len) as usize],
        r#""nearest""#
    );
}

#[test]
fn a_good_last_value_saves_a_bad_first_enum_value() {
    loads(preset(&preset_with(
        "1.21.60",
        r#""aim_assist": {"target_mode": "nearest", "target_mode": "angle"}"#,
    )));
}

/// Below 1.26.50 the game's legacy preset parser reads with the non-strict schema reader: a
/// bool member takes a number (`0` is `false`, any other `true`) and a float member, the
/// elements of the float pairs and triples included, takes `true` / `false` as 1 / 0.
#[test]
fn below_1_26_50_a_bool_takes_a_number_and_a_float_takes_a_bool() {
    for version in ["1.19.50", "1.21.60", "1.26.49"] {
        let document = loads(preset(&preset_with(version, COERCING_MEMBERS)));
        assert_eq!(document.snap_to_target, Some(true), "{version}");
        assert_eq!(document.continue_targeting, Some(false));
        assert_eq!(document.player_effects, Some(true));
        assert_eq!((document.pos_x, document.pos_y), (Some(1.0), Some(0.0)));
        assert_eq!(document.radius, Some(1.0));
        assert_eq!(document.horizontal_rotation_limit, Some(pair(1.0, 0.0)));
        assert_eq!(document.vertical_rotation_limit, Some(pair(0.0, 1.0)));
        assert_eq!(document.view_offset, Some(pair(1.0, 2.0)));
        assert_eq!(document.entity_offset, Some([0.0, 1.0, 3.0]));
        let aim_assist = document.aim_assist.as_ref().unwrap();
        assert_eq!(
            (aim_assist.angle, aim_assist.distance),
            (Some(pair(1.0, 0.0)), Some(1.0))
        );
    }
}
