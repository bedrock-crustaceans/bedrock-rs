//! Helpers of the camera stack tests: documents as text, and the findings of a stack's group.

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::camera::Cameras;

/// A preset document at `version` with `members` (a JSON object's members).
pub fn preset_json(version: &str, members: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:camera_preset": {{{members}}}}}"#)
}

/// A list document at `version` named `identifier` of `cameras` (a JSON array).
pub fn list_json(version: &str, identifier: &str, cameras: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:camera_list": {{"identifier": "{identifier}", "cameras": {cameras}}}}}"#
    )
}

/// A spline document at 1.26.0 with `splines` (the elements of the JSON array).
pub fn splines_json(splines: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.0", "minecraft:camera_custom_splines": {{"splines": [{splines}]}}}}"#
    )
}

/// One spline named `name` with `members` more; the required members are present unless
/// `members` repeats one.
pub fn spline_json(name: &str, members: &str) -> String {
    let default = |key: &str, value: &str| {
        if members.contains(&format!("\"{key}\"")) {
            String::new()
        } else {
            format!(r#", "{key}": {value}"#)
        }
    };
    let separator = if members.is_empty() { "" } else { ", " };
    format!(
        r#"{{"name": "{name}"{separator}{members}{}{}{}{}}}"#,
        default("total_time", "4.0"),
        default(
            "control_points",
            r#"[{"position": [0, 0, 0]}, {"position": [1, 2, 3]}]"#
        ),
        default("progress_key_frames", r#"[{"progress": 0.0, "time": 0.0}]"#),
        default(
            "rotation_key_frames",
            r#"[{"rotation": [0, 0, 0], "time": 0.0}]"#
        ),
    )
}

/// A camera entity document with `identifier` and `components` (a JSON object's members).
pub fn entity_json(identifier: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.10", "minecraft:camera_entity": {{"description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}}}"#
    )
}

/// A text that lives as long as the test binary (the pack helper takes `'static` files).
pub fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// `(code name, message)` of each finding of the group at `severity`: the camera loader's own;
/// the game's validator line beside an unknown reference is `validator_lines`'.
pub fn group(cameras: &Cameras, severity: Severity) -> Vec<(&'static str, String)> {
    cameras
        .diagnostics()
        .filter(|f| f.severity == severity && !is_validator_line(f))
        .map(|f| (f.code.id(), f.code.to_string()))
        .collect()
}

/// Whether `finding` is the game's link-pass line (`LinkedAssetValidator`).
pub fn is_validator_line(finding: &Diagnostic) -> bool {
    finding
        .code
        .to_string()
        .contains(":  Missing referenced asset ")
}

/// `(severity, json path, message)` of each validator line of the group.
pub fn validator_lines(cameras: &Cameras) -> Vec<(Severity, String, String)> {
    cameras
        .diagnostics()
        .filter(|f| is_validator_line(f))
        .map(|f| {
            (
                f.severity,
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect()
}
