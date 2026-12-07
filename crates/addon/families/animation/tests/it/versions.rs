//! The `format_version` of an animation file: what loads, the floor, the engine ceiling, and the
//! command version an event takes from the pack's `min_engine_version`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_animation::{EventString, OneOrMany};

use crate::common::{
    TYPE_ERROR, animation, bp, expect, expect_at, expect_prefix, file, loaded, rejected, rp, the,
    with_code,
};

/// The command version of the `timeline` event `/say hi` of `animation.x` in `cx`.
fn timeline_command_version(cx: &LoadContext) -> u8 {
    let document = loaded(animation(
        &file("1.8.0", r#"{"timeline": {"0.0": "/say hi"}}"#),
        cx,
    ));
    match &the(&document).timeline.as_ref().unwrap()["0.0"] {
        OneOrMany::One(EventString::Command {
            command,
            command_version,
        }) => {
            assert_eq!(command, "say hi");
            *command_version
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_animation_without_a_format_version_is_refused() {
    let d = rejected(animation(
        r#"{"animations": {"animation.x": {}}}"#,
        &rp(1, 21, 0),
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child format_version not found",
    );
}

#[test]
fn a_number_format_version_is_a_type_error() {
    let text = r#"{"format_version": 1.8, "animations": {"animation.x": {}}}"#;
    expect_prefix(
        &rejected(animation(text, &rp(1, 21, 0))),
        "core/unknown_child_option",
        Severity::Error,
        TYPE_ERROR,
    );
}

#[test]
fn the_beta_format_version_is_a_type_error() {
    expect_prefix(
        &rejected(animation(&file("beta", "{}"), &rp(1, 21, 0))),
        "core/unknown_child_option",
        Severity::Error,
        TYPE_ERROR,
    );
}

#[test]
fn a_format_version_below_1_8_0_is_refused() {
    let d = rejected(animation(&file("1.7.0", "{}"), &rp(1, 21, 0)));
    expect(
        &d,
        "core/version_below_min",
        Severity::Error,
        "Version 1.7.0 below min required version (1.8.0)",
    );
}

#[test]
fn a_pre_release_of_1_8_0_is_below_the_floor() {
    let d = rejected(animation(&file("1.8.0-beta.1", "{}"), &rp(1, 21, 0)));
    expect(
        &d,
        "core/version_below_min",
        Severity::Error,
        "Version 1.8.0-beta.1 below min required version (1.8.0)",
    );
}

#[test]
fn a_format_version_of_two_parts_loads() {
    loaded(animation(&file("1.10", "{}"), &rp(1, 21, 0)));
}

#[test]
fn an_animation_reads_the_same_at_1_8_0_and_1_10_0() {
    let body = r#"{"loop": true, "bones": {"a": {"position": [0, 1, 2]}}}"#;
    let old = loaded(animation(&file("1.8.0", body), &rp(1, 21, 0)));
    let new = loaded(animation(&file("1.10.0", body), &rp(1, 21, 0)));
    assert_eq!(old.animations, new.animations);
}

/// Vanilla makes no check: an animation file above the engine loads with a finding of ours; the
/// engine version itself loads without it.
#[test]
fn an_animation_above_the_engine_loads_with_an_unsupported_version_info_in_a_behavior_pack() {
    let engine = loaded(animation(&file("1.26.70", "{}"), &bp(1, 16, 0)));
    assert!(with_code(engine.diagnostics(), "core/unsupported_version").is_empty());
    let text = r#"{"format_version": "1.26.71", "animations": {"animation.x": {}}}"#;
    let document = loaded(animation(text, &bp(1, 16, 0)));
    expect_at(
        document.diagnostics(),
        "core/unsupported_version",
        Severity::Info,
        "format_version",
    );
}

/// Vanilla makes no check: an animation file above the engine loads with a finding of ours; the
/// engine version itself loads without it.
#[test]
fn an_animation_above_the_engine_loads_with_a_format_version_above_engine_info_in_a_resource_pack()
{
    let engine = bedrock_addon_core::version::ENGINE_VERSION;
    let itself = format!("{}.{}.{}", engine.major, engine.minor, engine.patch);
    let document = loaded(animation(&file(&itself, "{}"), &rp(1, 21, 0)));
    assert!(with_code(document.diagnostics(), "core/format_version_above_engine").is_empty());
    let above = format!("{}.{}.{}", engine.major, engine.minor, engine.patch + 1);
    let document = loaded(animation(&file(&above, "{}"), &rp(1, 21, 0)));
    expect_at(
        document.diagnostics(),
        "core/format_version_above_engine",
        Severity::Info,
        "format_version",
    );
}

#[test]
fn a_timeline_command_takes_the_command_version_of_the_pack() {
    assert_eq!(timeline_command_version(&rp(1, 16, 0)), 12);
    assert_eq!(timeline_command_version(&rp(1, 21, 0)), 39);
}
