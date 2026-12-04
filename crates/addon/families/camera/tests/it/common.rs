//! Helpers of the camera tests.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_camera::{CameraEntity, CameraList, CameraPreset, CameraSpline};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{loaded as loads, rejected as rejects};

/// The fixture folder of this family.
pub fn fixtures() -> std::path::PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
}

/// The text of the fixture file `path` (relative to the family's fixture folder).
pub fn fixture(path: &str) -> String {
    std::fs::read_to_string(fixtures().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Loads `json` as a file of `T` at `path`.
pub fn load<T: Content>(path: &'static str, json: &str) -> Result<Document<T>, Rejected> {
    T::parse(
        &PackPath::from_static(path),
        json.as_bytes(),
        &LoadContext::detached(),
    )
}

/// Loads `json` as a preset file.
pub fn preset(json: &str) -> Result<Document<CameraPreset>, Rejected> {
    load("cameras/presets/test.json", json)
}

/// Loads `json` as a list file.
pub fn list(json: &str) -> Result<Document<CameraList>, Rejected> {
    load("cameras/lists/test.json", json)
}

/// Loads `json` as a spline file.
pub fn spline(json: &str) -> Result<Document<CameraSpline>, Rejected> {
    load("cameras/splines/test.json", json)
}

/// Loads `json` as a camera entity document.
pub fn entity(json: &str) -> Result<Document<CameraEntity>, Rejected> {
    load("cameras/test.json", json)
}

/// `(code name, JSON path, message)` of each finding at `severity`.
pub fn at_severity<'a>(
    d: impl IntoIterator<Item = &'a Diagnostic>,
    severity: Severity,
) -> Vec<(&'static str, String, String)> {
    d.into_iter()
        .filter(|f| f.severity == severity)
        .map(|f| {
            (
                f.code.id(),
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect()
}

/// `(code name, JSON path, message)` of each error.
pub fn errors(d: &Diagnostics) -> Vec<(&'static str, String, String)> {
    at_severity(d, Severity::Error)
}

/// `(code name, JSON path, message)` of each information.
pub fn infos(d: &Diagnostics) -> Vec<(&'static str, String, String)> {
    at_severity(d, Severity::Info)
}

/// One expected finding.
pub fn finding(code: &'static str, path: &str, message: &str) -> (&'static str, String, String) {
    (code, path.to_owned(), message.to_owned())
}

/// The closing line of a preset file that failed.
pub fn failed_presets() -> (&'static str, String, String) {
    finding("camera/failed_presets", "", "Failed to load camera presets")
}

/// A preset document at `version` with `members` (a JSON object's members).
pub fn preset_json(version: &str, members: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:camera_preset": {{{members}}}}}"#)
}

/// A preset `ex:a` inheriting from `minecraft:free`, at `version`, with `members` more.
pub fn preset_with(version: &str, members: &str) -> String {
    preset_json(
        version,
        &format!(r#""identifier": "ex:a", "inherit_from": "minecraft:free", {members}"#),
    )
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

/// The message every unknown member of a preset file is refused with.
pub const UNRECOGNIZED: &str = "Unrecognized field on camera preset!";

/// The pair `[x, y]`.
pub fn pair(x: f32, y: f32) -> [f32; 2] {
    [x, y]
}

/// The message of a value outside `[min, max]`.
pub fn range(min: &str, max: &str) -> String {
    format!("the input is outside of the accepted range [{min}, {max}]")
}

/// The errors of a preset `ex:a` with `members`, at 1.19.50 and at 1.21.60 (vanilla's two
/// slices), which must agree; the closing line is checked and left out.
#[track_caller]
pub fn preset_errors(members: &str) -> Vec<(&'static str, String, String)> {
    let mut seen = None;
    for version in ["1.19.50", "1.21.60"] {
        let d = rejects(preset(&preset_with(version, members)));
        let mut found = errors(&d);
        assert_eq!(found.pop(), Some(failed_presets()), "{version}: {d:#?}");
        if let Some(earlier) = &seen {
            assert_eq!(earlier, &found, "{version}");
        }
        seen = Some(found);
    }
    seen.unwrap()
}

/// A preset `ex:a` with `members` loads at both slices without a warning or an error.
#[track_caller]
pub fn assert_preset_accepted(members: &str) {
    for version in ["1.19.50", "1.21.60"] {
        let document = loads(preset(&preset_with(version, members)));
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|f| f.severity < Severity::Warning),
            "{version}: {:#?}",
            document.diagnostics()
        );
    }
}

/// The members of a 1.19.50 preset that sets every one of them.
pub const EVERY_PRESET_MEMBER: &str = r#""identifier": "ex:all", "inherit_from": "minecraft:follow_orbit",
        "pos_x": 1, "pos_y": 2.5, "pos_z": -3, "rot_x": -45, "rot_y": 720,
        "rotation_speed": 180, "snap_to_target": true,
        "horizontal_rotation_limit": [10, 20], "vertical_rotation_limit": [30, 60],
        "continue_targeting": false, "tracking_radius": 25,
        "view_offset": [1, -1], "entity_offset": [0.5, 1.5, -2], "radius": 12,
        "yaw_limits_min": -90, "yaw_limits_max": 90, "listener": "player",
        "player_effects": true,
        "aim_assist": {"preset": "ex:aa", "target_mode": "distance", "angle": [40, 30], "distance": 8},
        "control_scheme": "camera_relative_strafe""#;

/// The names of the seven presets vanilla's packs ship.
pub const VANILLA_PRESETS: [&str; 7] = [
    "control_scheme_camera",
    "first_person",
    "fixed_boom",
    "follow_orbit",
    "free",
    "third_person",
    "third_person_front",
];

/// The errors of a spline file holding one spline `name` with `members`; the closing line is
/// checked and left out.
#[track_caller]
pub fn spline_errors(name: &str, members: &str) -> Vec<(&'static str, String, String)> {
    let d = rejects(spline(&splines_json(&spline_json(name, members))));
    let mut found = errors(&d);
    assert_eq!(
        found.pop(),
        Some(finding(
            "camera/splines_failed",
            "",
            "Custom camera splines not loaded correctly."
        )),
        "{d:#?}"
    );
    found
}

/// The JSON path of `path` in the first spline of a spline file.
pub fn spline_at(path: &str) -> String {
    format!("minecraft:camera_custom_splines/splines/0/{path}")
}

/// The payload member of a valid preset file, to put beside a `format_version`.
pub const PRESET_PAYLOAD: &str =
    r#""minecraft:camera_preset": {"identifier": "ex:a", "inherit_from": "minecraft:free"}"#;

/// The names of the seven camera entity documents vanilla's resource pack ships.
pub const VANILLA_ENTITIES: [&str; 7] = [
    "death",
    "first_person",
    "fixed_boom",
    "follow_orbit",
    "free",
    "third_person",
    "third_person_front",
];

/// The text of the vanilla camera entity `name`.
pub fn vanilla_entity(name: &str) -> String {
    fixture(&format!("vanilla_entities/cameras/{name}.json"))
}

/// The keys of the `components` of a camera entity document.
pub fn component_keys(text: &str) -> Vec<String> {
    let value: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(text).unwrap();
    let mut keys: Vec<String> = value
        .as_object()
        .unwrap()
        .get("minecraft:camera_entity")
        .unwrap()
        .as_object()
        .unwrap()
        .get("components")
        .unwrap()
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, _)| key.as_str().to_owned())
        .collect();
    keys.sort();
    keys
}

/// The members of a legacy preset whose values the game's non-strict reader coerces: a number
/// for a bool, a bool for a float.
pub const COERCING_MEMBERS: &str = r#""snap_to_target": 1, "continue_targeting": 0, "player_effects": 2.5,
        "pos_x": true, "pos_y": false, "pos_z": true, "rot_x": true, "rot_y": false,
        "rotation_speed": true, "tracking_radius": false, "radius": true,
        "yaw_limits_min": false, "yaw_limits_max": true,
        "horizontal_rotation_limit": [true, false], "vertical_rotation_limit": [false, true],
        "view_offset": [true, 2], "entity_offset": [false, true, 3],
        "aim_assist": {"angle": [true, false], "distance": true}"#;

/// The places of [`COERCING_MEMBERS`] that are coerced, in document order.
pub const COERCED_PLACES: [&str; 23] = [
    "snap_to_target",
    "continue_targeting",
    "player_effects",
    "pos_x",
    "pos_y",
    "pos_z",
    "rot_x",
    "rot_y",
    "rotation_speed",
    "tracking_radius",
    "radius",
    "yaw_limits_min",
    "yaw_limits_max",
    "horizontal_rotation_limit/0",
    "horizontal_rotation_limit/1",
    "vertical_rotation_limit/0",
    "vertical_rotation_limit/1",
    "view_offset/0",
    "entity_offset/0",
    "entity_offset/1",
    "aim_assist/angle/0",
    "aim_assist/angle/1",
    "aim_assist/distance",
];
