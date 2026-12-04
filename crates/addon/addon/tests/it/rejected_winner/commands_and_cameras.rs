//! Functions, aim-assist presets and camera presets.

use bedrock_addon::id::{AimAssistPresetId, CameraPresetId, FunctionPath};

use super::common::{behavior_copies, effective, errors_at, rejected_packs};

// ---- functions ------------------------------------------------------------------------------
//
// Functions combine whole-file, keyed by function name; the highest-priority pack wins and
// lower copies are ignored without a message. A bad line: with command version < 12 the line is
// dropped and the function loads; with 12 or more the whole function is skipped. Nothing is
// known about whether a skipped function still holds its name against the lower packs.
// Present behaviour: fallback. The refused top function does not reserve the name; the highest
// valid function below it is effective.

const FUNCTION_PATH: &str = "functions/x.mcfunction";
const FUNCTION: &str = "say hi\n";
/// No such command: the file names the function `x` and is refused.
const FUNCTION_REFUSED: &str = "notacommand hi\n";

fn function_x() -> FunctionPath {
    FunctionPath::parse("x")
}

#[test]
fn function_two_packs_a_refused_top_function_leaves_the_lower_function_effective() {
    let stack = behavior_copies(FUNCTION_PATH, &[FUNCTION_REFUSED, FUNCTION]);
    let functions = stack.functions();
    assert_eq!(effective(functions, &function_x()), Some("low"));
    assert_eq!(rejected_packs(functions.rejected()), ["top"]);
    assert_eq!(
        errors_at(functions.diagnostics(), "top", FUNCTION_PATH),
        ["function/failed_header", "function/unknown_command"]
    );
}

#[test]
fn function_three_packs_a_refused_top_function_leaves_the_middle_function_effective() {
    let stack = behavior_copies(FUNCTION_PATH, &[FUNCTION_REFUSED, FUNCTION, FUNCTION]);
    let functions = stack.functions();
    assert_eq!(effective(functions, &function_x()), Some("middle"));
    assert_eq!(rejected_packs(functions.rejected()), ["top"]);
    assert_eq!(
        errors_at(functions.diagnostics(), "top", FUNCTION_PATH),
        ["function/failed_header", "function/unknown_command"]
    );
}

// ---- aim-assist presets ---------------------------------------------------------------------
//
// A preset file carries exactly one preset; any failure skips that preset only, and the failed
// file registers nothing. A later load replaces an earlier one with the same identifier.
// Present behaviour: fallback. The refused top preset registers nothing; the highest valid
// preset below it is effective.

const AIM_PATH: &str = "aim_assist/presets/p.json";
const AIM: &str =
    r#"{"format_version": "1.21.120", "minecraft:aim_assist_preset": {"identifier": "test:p"}}"#;
/// An unknown member: the document names `test:p` and is refused.
const AIM_REFUSED: &str = r#"{"format_version": "1.21.120", "minecraft:aim_assist_preset": {"identifier": "test:p", "foo": 1}}"#;

fn preset_p() -> AimAssistPresetId {
    AimAssistPresetId::parse("test:p")
}

#[test]
fn aim_assist_two_packs_a_refused_top_preset_leaves_the_lower_preset_effective() {
    let stack = behavior_copies(AIM_PATH, &[AIM_REFUSED, AIM]);
    let aim = stack.aim_assist();
    assert_eq!(effective(&aim.presets, &preset_p()), Some("low"));
    assert_eq!(rejected_packs(aim.presets.rejected()), ["top"]);
    assert_eq!(
        errors_at(aim.diagnostics(), "top", AIM_PATH),
        ["core/unrecognized_field_worded"]
    );
}

#[test]
fn aim_assist_three_packs_a_refused_top_preset_leaves_the_middle_preset_effective() {
    let stack = behavior_copies(AIM_PATH, &[AIM_REFUSED, AIM, AIM]);
    let aim = stack.aim_assist();
    assert_eq!(effective(&aim.presets, &preset_p()), Some("middle"));
    assert_eq!(rejected_packs(aim.presets.rejected()), ["top"]);
    assert_eq!(
        errors_at(aim.diagnostics(), "top", AIM_PATH),
        ["core/unrecognized_field_worded"]
    );
}

// ---- camera presets -------------------------------------------------------------------------
//
// Per identifier, the last loaded wins: the later document replaces the earlier one whole. An
// invalid preset is discarded by a pass that runs once, after the presets of every pack are
// loaded; a file that fails to load stores no preset.
// Present behaviour, two kinds. A top file refused when it is read stores nothing: fallback
// (the highest valid preset below it is effective). A top preset that loads and is discarded
// by the pass over the merged presets had already replaced the lower ones: taken (the
// identifier has no preset).

const CAMERA_PATH: &str = "cameras/presets/same.json";
const CAMERA: &str = r#"{"format_version": "1.21.60", "minecraft:camera_preset": {"identifier": "ex:same", "inherit_from": "minecraft:free"}}"#;
/// An unknown member: the file names `ex:same` and is refused when it is read.
const CAMERA_REFUSED_FILE: &str = r#"{"format_version": "1.21.60", "minecraft:camera_preset": {"identifier": "ex:same", "inherit_from": "minecraft:free", "unexpected_field": 1.5}}"#;
/// An unknown parent: the file loads, and the pass over the merged presets discards it.
const CAMERA_DISCARDED: &str = r#"{"format_version": "1.21.60", "minecraft:camera_preset": {"identifier": "ex:same", "inherit_from": "ex:missing"}}"#;

fn same() -> CameraPresetId {
    CameraPresetId::parse("ex:same")
}

#[test]
fn camera_two_packs_a_refused_top_file_leaves_the_lower_preset_effective() {
    let stack = behavior_copies(CAMERA_PATH, &[CAMERA_REFUSED_FILE, CAMERA]);
    let cameras = stack.cameras();
    assert_eq!(effective(&cameras.presets, &same()), Some("low"));
    assert_eq!(rejected_packs(cameras.presets.rejected()), ["top"]);
    assert_eq!(
        errors_at(cameras.diagnostics(), "top", CAMERA_PATH),
        ["core/unrecognized_field_worded"]
    );
}

#[test]
fn camera_three_packs_a_refused_top_file_leaves_the_middle_preset_effective() {
    let stack = behavior_copies(CAMERA_PATH, &[CAMERA_REFUSED_FILE, CAMERA, CAMERA]);
    let cameras = stack.cameras();
    assert_eq!(effective(&cameras.presets, &same()), Some("middle"));
    assert_eq!(rejected_packs(cameras.presets.rejected()), ["top"]);
    assert_eq!(
        errors_at(cameras.diagnostics(), "top", CAMERA_PATH),
        ["core/unrecognized_field_worded"]
    );
}

#[test]
fn camera_two_packs_a_discarded_top_preset_takes_the_identifier_from_the_lower_preset() {
    let stack = behavior_copies(CAMERA_PATH, &[CAMERA_DISCARDED, CAMERA]);
    let cameras = stack.cameras();
    assert_eq!(effective(&cameras.presets, &same()), None);
    assert_eq!(rejected_packs(cameras.presets.rejected()), ["top"]);
    // The camera loader's line and the linked-asset validator's line beside it.
    assert_eq!(
        errors_at(cameras.diagnostics(), "top", CAMERA_PATH),
        ["camera/unknown_parent", "core/unresolved_reference_worded"]
    );
}

#[test]
fn camera_three_packs_a_discarded_top_preset_takes_the_identifier_from_both_lower_presets() {
    let stack = behavior_copies(CAMERA_PATH, &[CAMERA_DISCARDED, CAMERA, CAMERA]);
    let cameras = stack.cameras();
    assert_eq!(effective(&cameras.presets, &same()), None);
    assert_eq!(rejected_packs(cameras.presets.rejected()), ["top"]);
    // The camera loader's line and the linked-asset validator's line beside it.
    assert_eq!(
        errors_at(cameras.diagnostics(), "top", CAMERA_PATH),
        ["camera/unknown_parent", "core/unresolved_reference_worded"]
    );
}
