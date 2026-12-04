//! `format_version`: what reads as which version, the floor of 1.14.0 and the absence of a
//! ceiling, and the forms the game cannot read.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{FormatVersion, SemVersion};
use bedrock_addon_family_dialogue::codes as dialogue_codes;

use crate::common::*;

#[test]
fn a_format_version_of_1_13_0_is_out_of_range() {
    load_fixture("below_floor");
    let diagnostics = rejected(&fixture_text("below_floor/dialogue/old.json"));
    assert!(
        diagnostics
            .first_error()
            .is_some_and(|d| d.code.is(&dialogue_codes::OUT_OF_RANGE))
    );
}

#[test]
fn a_file_without_a_format_version_is_skipped() {
    load_fixture("missing_version");
    let diagnostics = rejected(&fixture_text("missing_version/dialogue/unversioned.json"));
    assert!(diagnostics.first_error().is_some_and(|d| {
        d.code
            .is(&dialogue_codes::NO_FORMAT_VERSION_MISSING_FORMAT_VERSION)
    }));
}

#[test]
fn a_format_version_of_1_14_0_loads() {
    let registry = load_fixture("floor_accepted");
    let floor = scene(&registry, "floor");
    assert_eq!(floor.text, plain("Loaded at the floor."));
    let file = loads(&fixture_text("floor_accepted/dialogue/floor.json"));
    assert_eq!(file.format_version, SemVersion::new(1, 14, 0));
}

#[test]
fn a_version_of_three_integers_is_read_and_other_arrays_are_malformed() {
    let registry = load_fixture("array_version");
    assert_eq!(scene(&registry, "array").text, plain("Hello."));
    let file = loads(&fixture_text("array_version/dialogue/full.json"));
    assert_eq!(file.format_version, SemVersion::new(1, 14, 0));
    for name in ["short", "mixed"] {
        let diagnostics = rejected(&fixture_text(&format!(
            "array_version/dialogue/{name}.json"
        )));
        assert!(diagnostics.first_error().is_some_and(|d| {
            d.code
                .is(&dialogue_codes::NO_FORMAT_VERSION_MALFORMED_FORMAT_VERSION)
        }));
    }
}

#[test]
fn a_version_written_as_a_number_is_malformed() {
    load_fixture("number_version");
}

#[test]
fn a_version_far_above_the_engine_loads_without_a_finding() {
    let registry = load_fixture("no_upper_bound");
    assert_eq!(registry.diagnostics().count(), 0);
    let file = loads(&fixture_text("no_upper_bound/dialogue/future.json"));
    assert_eq!(file.format_version, SemVersion::new(99, 0, 0));
}

#[test]
fn version_strings_follow_the_game_s_grammar() {
    let registry = load_fixture("version_string_forms");
    assert_eq!(scene(&registry, "beta").text, plain("Hello."));
}

/// The game reads the literal `beta` as its sentinel 9999.9999.9999-beta without a content-log
/// line; we report it as an info.
#[test]
fn beta_reads_as_9999_9999_9999_with_an_info() {
    let file = loads(&fixture_text("version_string_forms/dialogue/beta.json"));
    assert_eq!(
        (
            file.format_version.major,
            file.format_version.minor,
            file.format_version.patch
        ),
        (9999, 9999, 9999)
    );
    assert_eq!(
        names(file.diagnostics(), Severity::Info),
        ["core/invalid_value"]
    );
}

#[test]
fn beta_is_not_marked_as_a_beta_document() {
    // "beta" is a version like any other here: the one shape reads it, not a beta struct.
    let beta = loads(r#"{"format_version": "beta", "minecraft:npc_dialogue": {"scenes": []}}"#);
    assert_eq!(
        beta.version().written,
        Some(FormatVersion::new(9999, 9999, 9999))
    );
    assert!(!beta.version().beta);
}

#[test]
fn a_file_s_version_record_is_its_format_version_read_by_the_one_shape() {
    let document = loads(
        r#"{"format_version": "1.20.30", "minecraft:npc_dialogue": {"scenes": [
        {"scene_tag": "a", "text": 5, "buttons": [{"name": 1}]}]}}"#,
    );
    let version = document.version();
    assert_eq!(version.written, Some(FormatVersion::new(1, 20, 30)));
    assert_eq!(version.effective, FormatVersion::new(1, 20, 30));
    assert_eq!(version.parsed_as, FormatVersion::new(1, 14, 0));
    assert!(!version.beta && !version.upgraded);
}

#[test]
fn the_floor_is_1_14_0_inclusive_and_there_is_no_ceiling() {
    for (written, version) in [
        (r#""1.14.0""#, "1.14.0"),
        (r#""1.14""#, "1.14.0"),
        (r#""1.14.1""#, "1.14.1"),
        (r#""1.15""#, "1.15.0"),
        (r#""2""#, "2.0.0"),
        (r#""1.14.0+build""#, "1.14.0+build"),
        (r#""1.14.1-beta""#, "1.14.1-beta"),
        (r#""1.15.0-rc.1+build.5""#, "1.15.0-rc.1+build.5"),
        (r#""2.0.0+x""#, "2.0.0+x"),
        (r#""65535.65535.65535""#, "65535.65535.65535"),
        (r#""10000.0.0""#, "10000.0.0"),
        (r"[1, 14, 0]", "1.14.0"),
        (r"[65535, 0, 0]", "65535.0.0"),
    ] {
        assert_eq!(
            version_outcome(written),
            Ok(version.to_owned()),
            "{written}"
        );
    }
    for written in [
        r#""1.13.65535""#,
        r#""1.13""#,
        r#""1""#,
        r#""0""#,
        r#""0.14.0""#,
        r#""0.0.0""#,
        r#""1.14.0-beta""#,
        r"[1, 13, 9]",
        r"[0, 99, 0]",
    ] {
        assert_eq!(
            version_outcome(written),
            Err("dialogue/out_of_range"),
            "{written}"
        );
    }
}

#[test]
fn a_version_the_game_cannot_read_is_malformed() {
    for written in [
        r#""""#,
        r#""*""#,
        r#""abc""#,
        r#""01.14.0""#,
        r#""1.014.0""#,
        r#""1.14.00""#,
        r#""1.14.0.0""#,
        r#""1..0""#,
        r#""1.14.""#,
        r#""100000.0.0""#,
        r#""65536.0.0""#,
        r#""v1.14.0""#,
        r#""1.14.0 ""#,
        // `SemVerRegex` takes `-<pre>` and `+<build>` only after the third number.
        r#""1.15-beta""#,
        r#""2-rc""#,
        r#""1.14+b""#,
        r#""2+x""#,
        r#""1.14-beta""#,
        r#""1-rc""#,
        r#""1.14.0-""#,
        r#""1.14.0+""#,
        r#""Beta""#,
        "1.14",
        "2",
        "true",
        "false",
        "{}",
        "[]",
        "[1, 14]",
        "[1, 14, 0, 0]",
        r#"[1, "14", 0]"#,
        "[1, 14, -1]",
        "[65536, 0, 0]",
    ] {
        assert_eq!(
            version_outcome(written),
            Err("dialogue/no_format_version_malformed_format_version"),
            "{written}"
        );
    }
}

#[test]
fn an_absent_or_null_version_is_missing() {
    assert_eq!(
        version_outcome("null"),
        Err("dialogue/no_format_version_missing_format_version")
    );
    let diagnostics = rejected(r#"{"minecraft:npc_dialogue": {"scenes": []}}"#);
    assert_eq!(
        names(&diagnostics, Severity::Error),
        ["dialogue/no_format_version_missing_format_version"]
    );
}

/// The game reads a version array of "exactly 3 elements, each convertible to uint". jsoncpp's
/// `isConvertibleTo(uintValue)` admits `null` (0), booleans (0 / 1) and non-negative reals
/// (truncated), as the manifest's reader of the same `SemVersion::fromJsonArray` does;
/// core's `SemVersion::from_json` takes numbers only, so dialogue reads the array
/// itself.
#[test]
fn version_array_elements_convert_to_unsigned_as_jsoncpp_does() {
    for (written, version) in [
        ("[1, 14, 0]", "1.14.0"),
        ("[1.5, 14, 0]", "1.14.0"),
        ("[1, 14, 0.0]", "1.14.0"),
        ("[1, 14.9, 0.9]", "1.14.0"),
        ("[true, 14, 0]", "1.14.0"),
        ("[1, 14, null]", "1.14.0"),
        ("[1, 14, false]", "1.14.0"),
        ("[2, null, null]", "2.0.0"),
        ("[1, 14, true]", "1.14.1"),
        ("[65535.9, 0, 0]", "65535.0.0"),
        ("[1, 14, -0.0]", "1.14.0"),
    ] {
        assert_eq!(
            version_outcome(written),
            Ok(version.to_owned()),
            "{written}"
        );
    }
    // Read, and below the floor.
    for written in [
        "[null, 14, 0]",
        "[false, 99, 0]",
        "[true, 13, 9]",
        "[0.9, 99, 0]",
    ] {
        assert_eq!(
            version_outcome(written),
            Err("dialogue/out_of_range"),
            "{written}"
        );
    }
    // Not convertible, out of range, or not three elements.
    for written in [
        r#"["1", 14, 0]"#,
        r#"[1, 14, ""]"#,
        "[[1], 14, 0]",
        "[1, {}, 0]",
        "[-0.5, 14, 0]",
        "[1, 14, -1]",
        "[1, -1.0, 0]",
        "[65536, 0, 0]",
        "[65536.0, 0, 0]",
        "[1, 14, 1e9]",
        "[null, null]",
        "[true, true, true, true]",
        "[]",
    ] {
        assert_eq!(
            version_outcome(written),
            Err("dialogue/no_format_version_malformed_format_version"),
            "{written}"
        );
    }
}
