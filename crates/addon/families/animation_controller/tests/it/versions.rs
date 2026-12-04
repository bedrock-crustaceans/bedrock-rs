//! The `format_version` of a controller file: the family's own gate (floor, engine ceiling,
//! the shapes it refuses), which struct each version reads as, and the behaviours a version
//! switches on (lower-cased transitions, legacy event skipping, the command version of the
//! pack).

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::Versioned;
use bedrock_addon_family_animation_controller::history::{AnimationControllerHistory, v1_8_0};
use bedrock_addon_family_animation_controller::{AnimationControllerFile, EventString};

use crate::common::{
    TYPE_ERROR, bp, controller, ctrl, expect, expect_at, expect_prefix, lines, loaded, rejected,
    rp, state,
};

/// Whether controller `controller.animation.x` of a file of `version` skips the legacy events.
fn skipping(version: &str) -> bool {
    let document = loaded(controller(&ctrl(version, "{}"), &bp(1, 16, 0)));
    document.animation_controllers["controller.animation.x"].legacy_event_skipping
}

// ---- the gate ----

#[test]
fn a_file_without_a_format_version_is_refused() {
    let d = rejected(controller(
        r#"{"animation_controllers": {}}"#,
        &rp(1, 16, 0),
    ));
    expect(
        &d,
        "animation_controller/ill_formatted_missing_format_version",
        Severity::Error,
        "Error: ill-formatted/missing \"format_version\" field. Skipping.",
    );
}

#[test]
fn a_number_format_version_is_ill_formatted() {
    let number = ctrl("1.10.0", "{}").replace("\"1.10.0\"", "1.10");
    let d = rejected(controller(&number, &bp(1, 16, 0)));
    expect(
        &d,
        "animation_controller/ill_formatted_unsupported_version",
        Severity::Error,
        "Error: ill-formatted/missing \"format_version\" field. Skipping.",
    );
}

#[test]
fn an_array_format_version_is_a_type_error() {
    let text = ctrl("1.10.0", "{}").replace("\"1.10.0\"", "[1, 10, 0]");
    expect_prefix(
        &rejected(controller(&text, &rp(1, 16, 0))),
        "animation_controller/unknown_option_type",
        Severity::Error,
        TYPE_ERROR,
    );
}

#[test]
fn a_format_version_below_1_8_0_is_refused() {
    for version in ["1.7.0", "1.7.9", "0.9.0"] {
        let d = rejected(controller(&ctrl(version, "{}"), &rp(1, 16, 0)));
        expect(
            &d,
            "animation_controller/unknown_format_version",
            Severity::Error,
            &format!(
                "Unknown/unsupported version value specified in \"format_version\" field: {version}"
            ),
        );
    }
}

#[test]
fn a_format_version_above_the_engine_is_refused() {
    for version in ["99.0.0", "1.26.61"] {
        let d = rejected(controller(&ctrl(version, "{}"), &rp(1, 16, 0)));
        expect(
            &d,
            "animation_controller/exceeds_game",
            Severity::Error,
            &format!(
                "Error: animation controller file format version: {version} exceeds game version: 1.26.60.  Skipping."
            ),
        );
    }
}

#[test]
fn the_format_version_key_matches_in_any_case_with_an_info() {
    let text = ctrl("1.10.0", "{}").replace("format_version", "Format_Version");
    let document = loaded(controller(&text, &rp(1, 16, 0)));
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 10, 0))
    );
    let infos: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| {
            d.severity >= Severity::Warning || d.code.id() != "core/non_canonical_member_case"
        })
        .collect();
    assert!(
        infos.iter().all(|d| d.severity < Severity::Warning),
        "{:?}",
        lines(document.diagnostics())
    );
    expect_at(
        document.diagnostics(),
        "core/non_canonical_member_case",
        Severity::Info,
        "Format_Version",
    );
}

// ---- the struct of each version ----

#[test]
fn the_chain_runs_from_1_8_0_to_1_10_0() {
    assert_eq!(
        <v1_8_0::AnimationControllerFile as Versioned>::VERSION,
        FormatVersion::new(1, 8, 0)
    );
    assert_eq!(
        <AnimationControllerFile as Versioned>::VERSION,
        FormatVersion::new(1, 10, 0)
    );
}

#[test]
fn each_format_version_reads_as_the_struct_of_its_range() {
    let cx = bp(1, 16, 0);
    let as_written = |v: &str| {
        AnimationControllerFile::parse_as_written(
            &PackPath::from_static("animation_controllers/x.json"),
            ctrl(v, "{}").as_bytes(),
            &cx,
        )
        .unwrap()
        .into_value()
    };
    for version in ["1.8.0", "1.9.9", "1.10.0-beta.1"] {
        assert!(
            matches!(as_written(version), AnimationControllerHistory::V1_8_0(_)),
            "{version}"
        );
    }
    for version in ["1.10.0", "1.26.50"] {
        assert!(
            matches!(as_written(version), AnimationControllerHistory::V1_10_0(_)),
            "{version}"
        );
    }
}

#[test]
fn a_format_version_of_two_parts_reads_as_1_10_without_an_upgrade() {
    let document = loaded(controller(&ctrl("1.10", "{}"), &rp(1, 16, 0)));
    assert!(!document.version().upgraded);
}

#[test]
fn a_pre_release_of_1_10_0_reads_as_1_8_0_with_an_info() {
    let document = loaded(controller(&ctrl("1.10.0-beta.1", "{}"), &rp(1, 16, 0)));
    assert!(document.version().upgraded);
    expect_at(
        document.diagnostics(),
        "core/prerelease_format_version",
        Severity::Info,
        "",
    );
}

// ---- what a version switches on ----

#[test]
fn transitions_are_lower_cased_in_a_file_below_1_17_30() {
    let state = r#"{"transitions": [{"idle": "q.get_name == 'Dinnerbone'"}]}"#;
    let old = loaded(controller(&ctrl("1.17.20", state), &bp(1, 16, 0)));
    let new = loaded(controller(&ctrl("1.17.30", state), &bp(1, 16, 0)));
    let view = |file: &AnimationControllerFile| {
        let c = &file.animation_controllers["controller.animation.x"];
        let t = &c.states["default"].transitions.as_ref().unwrap()[0];
        (c.transition_expression(t), c.lowercase_transitions)
    };
    assert_eq!(view(&old), ("q.get_name == 'dinnerbone'".to_owned(), true));
    assert_eq!(view(&new), ("q.get_name == 'Dinnerbone'".to_owned(), false));
}

/// `legacy_event_skipping` is decided per file. The game takes the version of the first file of
/// each cache bucket: a 1.17.30 file loaded after a 1.18.10 file in one process shares that
/// bucket's stored version and starts without skipping; here each file decides for itself.
#[test]
fn legacy_event_skipping_ends_at_1_18_10() {
    assert!(skipping("1.18.0"));
    assert!(!skipping("1.18.10"));
}

#[test]
fn legacy_event_skipping_follows_the_file_whatever_the_pack() {
    for cx in [rp(1, 16, 0), bp(1, 20, 50), rp(1, 21, 0), rp(1, 26, 10)] {
        let document = loaded(controller(&ctrl("1.10.0", "{}"), &cx));
        let c = &document.animation_controllers["controller.animation.x"];
        assert!(c.legacy_event_skipping && c.lowercase_transitions);
    }
}

#[test]
fn an_event_command_takes_the_command_version_of_the_pack() {
    let version = |cx| match &state(&loaded(controller(
        &ctrl("1.10.0", r#"{"on_entry": ["/say hi"]}"#),
        &cx,
    )))
    .on_entry
    .as_ref()
    .unwrap()[0]
    {
        EventString::Command {
            command_version, ..
        } => *command_version,
        other => panic!("{other:?}"),
    };
    assert_eq!(version(rp(1, 16, 0)), 12);
    assert_eq!(version(rp(1, 21, 0)), 39);
}
