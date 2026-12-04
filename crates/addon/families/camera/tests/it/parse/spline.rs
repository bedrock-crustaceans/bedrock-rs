//! Reading a spline file: its members, and what is refused.

use bedrock_addon_family_camera::{
    CameraSpline, ControlPoint, Easing, ProgressKeyFrame, RotationKeyFrame, Spline, SplineType,
};

use crate::common::*;

#[test]
fn every_member_of_a_spline_file_reads_into_its_field() {
    // The member table and the struct agree key for key: a document with every member equals
    // the value built by hand.
    let document = loads(spline(&splines_json(
        r#"{"name": "ex:all", "total_time": 6.5, "spline_type": "linear",
        "control_points": [{"position": [1, 2, 3]}, {"position": [-4, 5.5, 6]}],
        "progress_key_frames": [{"progress": 0.25, "time": 1.5, "easing": "out_expo"}, {"progress": 1, "time": 6.5}],
        "rotation_key_frames": [{"rotation": [10, 20, 30], "time": 2, "easing": "in_back"}]}"#,
    )));
    assert_eq!(
        document.value(),
        &CameraSpline {
            splines: vec![Spline {
                name: "ex:all".to_owned(),
                total_time: 6.5,
                spline_type: Some(SplineType::Linear),
                control_points: vec![
                    ControlPoint {
                        position: [1.0, 2.0, 3.0]
                    },
                    ControlPoint {
                        position: [-4.0, 5.5, 6.0]
                    },
                ],
                progress_key_frames: vec![
                    ProgressKeyFrame {
                        progress: 0.25,
                        time: 1.5,
                        easing: Some(Easing::OutExpo),
                    },
                    ProgressKeyFrame {
                        progress: 1.0,
                        time: 6.5,
                        easing: None,
                    },
                ],
                rotation_key_frames: vec![RotationKeyFrame {
                    rotation: [10.0, 20.0, 30.0],
                    time: 2.0,
                    easing: Some(Easing::InBack),
                }],
            }],
        }
    );
}

#[test]
fn a_well_formed_name_and_a_linear_type_read_into_the_spline() {
    let document = loads(spline(&splines_json(&spline_json(
        "Ex_1:S_2",
        r#""spline_type": "linear", "total_time": 0"#,
    ))));
    assert!(document.diagnostics().is_empty());
    let first = &document.splines[0];
    assert_eq!(first.name, "Ex_1:S_2");
    assert_eq!(first.spline_type, Some(SplineType::Linear));
    assert_eq!(first.total_time, 0.0);
    assert_eq!(first.control_points.len(), 2);
    assert_eq!(first.control_points[1].position, [1.0, 2.0, 3.0]);
}

#[test]
fn easing_names_read_into_both_kinds_of_key_frame() {
    let document = loads(spline(&splines_json(&spline_json(
        "ex:s",
        r#""progress_key_frames": [{"progress": 0.5, "time": 1, "easing": "in_out_back"}], "rotation_key_frames": [{"rotation": [0, 90, 0], "time": 1, "easing": "spring"}]"#,
    ))));
    let first = &document.splines[0];
    assert_eq!(first.progress_key_frames[0].easing, Some(Easing::InOutBack));
    assert_eq!(first.rotation_key_frames[0].easing, Some(Easing::Spring));
    assert_eq!(first.rotation_key_frames[0].rotation, [0.0, 90.0, 0.0]);
    assert_eq!(first.progress_key_frames[0].progress, 0.5);
}

#[test]
fn a_spline_without_a_type_is_a_catmull_rom_curve_and_the_member_stays_unset() {
    let document = loads(spline(&splines_json(&spline_json("ex:s", ""))));
    let first = &document.splines[0];
    assert_eq!(first.spline_type, None);
    assert_eq!(first.spline_type(), SplineType::Catmullrom);
}

#[test]
fn an_easing_outside_the_table_is_an_invalid_enum_value() {
    for (frames, key_frame) in [
        (
            "progress_key_frames",
            r#"{"progress": 0.5, "time": 1, "easing": "ease_in"}"#,
        ),
        (
            "rotation_key_frames",
            r#"{"rotation": [0, 0, 0], "time": 1, "easing": "ease_in"}"#,
        ),
    ] {
        let found = spline_errors("ex:s", &format!(r#""{frames}": [{key_frame}]"#));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(
            (found[0].0, found[0].1.clone()),
            (
                "core/invalid_enum_value",
                spline_at(&format!("{frames}/0/easing"))
            )
        );
    }
}

#[test]
fn vanillas_32_easing_names_are_all_read() {
    assert_eq!(Easing::NAMES.len(), 32);
    for name in Easing::NAMES {
        let document = loads(spline(&splines_json(&spline_json(
            "ex:s",
            &format!(
                r#""progress_key_frames": [{{"progress": 0, "time": 0, "easing": "{name}"}}]"#
            ),
        ))));
        assert!(
            document.splines[0].progress_key_frames[0].easing.is_some(),
            "{name}"
        );
    }
}

#[test]
fn a_spline_file_without_splines_is_refused() {
    let d = rejects(spline(
        r#"{"format_version": "1.26.0", "minecraft:camera_custom_splines": {}}"#,
    ));
    assert_eq!(
        errors(&d)[0],
        finding(
            "core/missing_required_field_worded",
            "minecraft:camera_custom_splines/splines",
            "missing required field"
        )
    );
}

fn missing(path: &str) -> (&'static str, String, String) {
    finding(
        "core/missing_required_field_worded",
        &spline_at(path),
        "missing required field",
    )
}

#[test]
fn a_spline_without_its_required_members_is_refused() {
    let d = rejects(spline(&splines_json(r#"{"spline_type": "linear"}"#)));
    let mut found = errors(&d);
    found.pop();
    assert_eq!(
        found,
        [
            missing("name"),
            missing("total_time"),
            missing("control_points"),
            missing("progress_key_frames"),
            missing("rotation_key_frames"),
        ]
    );
}

#[test]
fn a_control_point_without_a_position_is_refused() {
    assert_eq!(
        spline_errors("ex:s", r#""control_points": [{}]"#),
        [missing("control_points/0/position")]
    );
}

#[test]
fn a_progress_key_frame_without_its_members_is_refused() {
    assert_eq!(
        spline_errors("ex:s", r#""progress_key_frames": [{}]"#),
        [
            missing("progress_key_frames/0/progress"),
            missing("progress_key_frames/0/time")
        ]
    );
}

#[test]
fn a_rotation_key_frame_without_its_members_is_refused() {
    assert_eq!(
        spline_errors("ex:s", r#""rotation_key_frames": [{}]"#),
        [
            missing("rotation_key_frames/0/rotation"),
            missing("rotation_key_frames/0/time")
        ]
    );
}

/// An unknown member fails the file under the strict mask, with cereal's text.
#[test]
fn an_unknown_spline_member_fails_the_file() {
    assert_eq!(
        spline_errors("ex:s", r#""loop": true"#),
        [finding(
            "core/unrecognized_field_worded",
            &spline_at("loop"),
            "this member was found in the input, but is not present in the Schema"
        )]
    );
}

#[test]
fn a_position_of_two_numbers_is_refused() {
    let found = spline_errors("ex:s", r#""control_points": [{"position": [0, 0]}]"#);
    assert_eq!(
        (found[0].0, found[0].1.as_str()),
        (
            "core/invalid_type",
            spline_at("control_points/0/position").as_str()
        )
    );
}

#[test]
fn a_third_root_member_of_a_spline_file_fails_the_envelope() {
    const TWO_MEMBERS: &str = "A Minecraft Document must have exactly two members: \"format_version\" and a payload member";
    let text = splines_json(&spline_json("ex:s", ""));
    loads(spline(&text));
    let extra = text.replacen('{', r#"{"extra": 1, "#, 1);
    let d = rejects(spline(&extra));
    assert_eq!(
        errors(&d),
        [
            finding("core/document_member_count", "", TWO_MEMBERS),
            finding(
                "camera/splines_failed",
                "",
                "Custom camera splines not loaded correctly."
            )
        ]
    );
}
