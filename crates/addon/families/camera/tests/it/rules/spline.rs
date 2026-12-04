//! The findings of a spline file.

use crate::common::*;

#[test]
fn a_spline_name_without_a_namespace_and_a_name_is_refused() {
    for name in ["nonamespace", "a:b:c", ":s", "ex:", "ex:with-dash", ""] {
        assert_eq!(
            spline_errors(name, ""),
            [finding(
                "camera/spline_name",
                &spline_at("name"),
                "\"name\" must be in \"namespace:name\" format."
            )],
            "{name}"
        );
    }
}

#[test]
fn a_spline_type_other_than_catmullrom_or_linear_is_refused() {
    for spline_type in ["bezier", "Linear", "", "linear "] {
        assert_eq!(
            spline_errors("ex:s", &format!(r#""spline_type": "{spline_type}""#)),
            [finding(
                "camera/spline_type",
                &spline_at("spline_type"),
                "\"spline_type\" must be either \"catmullrom\" or \"linear\"."
            )],
            "{spline_type}"
        );
    }
}

#[test]
fn a_negative_progress_key_frame_time_is_refused() {
    assert_eq!(
        spline_errors(
            "ex:s",
            r#""progress_key_frames": [{"progress": 0.5, "time": 0}, {"progress": 1, "time": -0.5}]"#
        ),
        [finding(
            "camera/spline_progress_time",
            &spline_at("progress_key_frames/1/time"),
            "Time cannot be a negative value."
        )]
    );
}

#[test]
fn a_negative_total_time_is_refused() {
    assert_eq!(
        spline_errors("ex:s", r#""total_time": -1"#),
        [finding(
            "camera/spline_total_time",
            &spline_at("total_time"),
            "Total time cannot be a negative value."
        )]
    );
}

#[test]
fn a_progress_outside_0_to_1_is_refused() {
    for progress in ["1.5", "-0.5"] {
        assert_eq!(
            spline_errors(
                "ex:s",
                &format!(r#""progress_key_frames": [{{"progress": {progress}, "time": 0}}]"#)
            ),
            [finding(
                "camera/spline_progress",
                &spline_at("progress_key_frames/0/progress"),
                "The progress values must be between 0.0 and 1.0."
            )],
            "{progress}"
        );
    }
}

/// The rotation key frame's text has no final period.
#[test]
fn a_negative_rotation_key_frame_time_is_refused() {
    assert_eq!(
        spline_errors(
            "ex:s",
            r#""rotation_key_frames": [{"rotation": [0, 0, 0], "time": -1}]"#
        ),
        [finding(
            "camera/spline_rotation_time",
            &spline_at("rotation_key_frames/0/time"),
            "Time cannot be a negative value"
        )]
    );
}

#[test]
fn the_ends_of_each_spline_range_load() {
    loads(spline(&splines_json(&spline_json(
        "ex:s",
        r#""total_time": 0, "progress_key_frames": [{"progress": 0, "time": 0}, {"progress": 1, "time": 0}], "rotation_key_frames": [{"rotation": [0, 0, 0], "time": 0}]"#,
    ))));
}
