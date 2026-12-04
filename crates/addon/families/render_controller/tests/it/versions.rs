//! `format_version` of a render controller file: one struct from 1.8.0 up to the schema's
//! maximum, 65535.0.0, with no upgrade step.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{RangeModel, Selection, select_versions};

use crate::common::{
    TYPE_ERROR, clean, count, expect, expect_prefix, find, fixture, lines, loaded, parse, rejected,
    rp, test_controller, with,
};

const V1_8_0: FormatVersion = FormatVersion::new(1, 8, 0);

/// The chain is contiguous by construction (one struct); the range model that describes the
/// loader is "from the floor up to a ceiling that is not the engine": 65535.0.0.
#[test]
fn the_one_struct_covers_1_8_0_to_the_schema_maximum() {
    let select = |version, prerelease| {
        select_versions(
            &[V1_8_0],
            V1_8_0,
            RangeModel::ClosedToEngine,
            Some(FormatVersion::new(65535, 0, 0)),
            &FormatVersionInput {
                version: Some(version),
                beta_literal: false,
                prerelease,
            },
        )
    };
    assert_eq!(select(V1_8_0, false), Selection::Struct(0));
    assert_eq!(
        select(FormatVersion::new(1, 10, 0), false),
        Selection::Struct(0)
    );
    assert_eq!(
        select(FormatVersion::new(65535, 0, 0), false),
        Selection::Struct(0)
    );
    assert_eq!(
        select(FormatVersion::new(1, 7, 99), false),
        Selection::BelowFloor
    );
    assert_eq!(select(V1_8_0, true), Selection::BelowFloor);
    assert_eq!(
        select(FormatVersion::new(65535, 0, 1), false),
        Selection::Unsupported
    );
}

/// The vanilla bow file is written `"1.10"`: read as 1.8.0, not upgraded, the same value as
/// the file written at 1.8.0.
#[test]
fn a_1_10_file_is_read_as_1_8_0() {
    let text = fixture("bow.render_controllers.json");
    let short = loaded(parse(&text, &rp(1, 21, 100)));
    clean(short.diagnostics());
    assert_eq!(short.format_version, FormatVersion::new(1, 10, 0));
    assert_eq!(short.version().written, Some(FormatVersion::new(1, 10, 0)));
    assert_eq!(short.version().parsed_as, V1_8_0);
    assert!(!short.version().upgraded);
    let old = loaded(parse(
        &text.replace("\"1.10\"", "\"1.8.0\""),
        &rp(1, 21, 100),
    ));
    assert_eq!(short.render_controllers, old.render_controllers);
}

#[test]
fn a_format_version_below_1_8_0_is_refused() {
    let d = rejected(parse(&with("").replace("1.8.0", "1.7.0"), &rp(1, 21, 100)));
    expect(
        &d,
        "core/version_below_min",
        Severity::Error,
        "Version 1.7.0 below min required version (1.8.0)",
    );
    // The floor itself loads.
    loaded(parse(&with(""), &rp(1, 21, 100)));
}

#[test]
fn a_file_without_a_format_version_is_refused() {
    let text = format!(r#"{{"render_controllers": {{{}}}}}"#, test_controller(""));
    let d = rejected(parse(&text, &rp(1, 21, 100)));
    expect(
        &d,
        "render_controller/required_child",
        Severity::Error,
        "Required child format_version not found",
    );
}

#[test]
fn a_format_version_that_is_no_version_string_is_a_type_error() {
    for written in ["1.8", "[1, 8, 0]", "\"beta\"", "\"abc\"", "\"*\"", "null"] {
        let text = with("").replace("\"1.8.0\"", written);
        let d = rejected(parse(&text, &rp(1, 21, 100)));
        expect_prefix(
            &d,
            "render_controller/unknown_option_type",
            Severity::Error,
            TYPE_ERROR,
        );
        assert_eq!(d.len(), 1, "{written}: {:?}", lines(&d));
    }
}

#[test]
fn a_format_version_above_the_engine_loads_with_an_info() {
    let document = loaded(parse(&with("").replace("1.8.0", "99.0.0"), &rp(1, 21, 100)));
    clean(document.diagnostics());
    let info = find(
        document.diagnostics(),
        "core/format_version_above_engine",
        Severity::Info,
    )
    .unwrap();
    assert_eq!(info.location.json_path.to_string(), "format_version");
    assert_eq!(document.version().parsed_as, V1_8_0);
    // At the engine version itself nothing is said.
    let engine = bedrock_addon_core::version::ENGINE_VERSION.to_string();
    let document = loaded(parse(&with("").replace("1.8.0", &engine), &rp(1, 21, 100)));
    assert_eq!(
        count(
            document.diagnostics(),
            "core/format_version_above_engine",
            Severity::Info
        ),
        0
    );
}

#[test]
fn a_format_version_above_65535_0_0_is_refused() {
    let d = rejected(parse(
        &with("").replace("1.8.0", "65535.0.1"),
        &rp(1, 21, 100),
    ));
    expect(
        &d,
        "render_controller/above_max_version",
        Severity::Error,
        "Version 65535.0.1 greater than max allowed version (65535.0.0)",
    );
    // The maximum itself loads.
    loaded(parse(
        &with("").replace("1.8.0", "65535.0.0"),
        &rp(1, 21, 100),
    ));
}

#[test]
fn a_prerelease_format_version_loads_with_an_info() {
    let document = loaded(parse(
        &with("").replace("1.8.0", "1.10.0-beta.1"),
        &rp(1, 21, 100),
    ));
    assert!(
        find(
            document.diagnostics(),
            "core/prerelease_format_version",
            Severity::Info
        )
        .is_some()
    );
}

#[test]
fn a_prerelease_of_the_floor_is_below_it() {
    let d = rejected(parse(
        &with("").replace("1.8.0", "1.8.0-beta.1"),
        &rp(1, 21, 100),
    ));
    expect_prefix(
        &d,
        "core/version_below_min",
        Severity::Error,
        "Version 1.8.0-beta.1 below",
    );
}
