//! `SemVersion` read from a string in every form the game accepts.

use bedrock_addon_core::version::SemVersion;
use bedrock_addon_test_support::json::strict as json;

use super::common::sem;

#[test]
fn a_full_version_string_reads_its_three_numbers() {
    let v = sem("1.21.60");
    assert_eq!((v.major, v.minor, v.patch), (1, 21, 60));
    assert_eq!(v.pre_release, "");
    assert!(!v.is_any());
    assert_eq!(v, SemVersion::new(1, 21, 60));
}

#[test]
fn a_partial_version_string_fills_zeros() {
    // "1.10" loads as 1.10.0.
    assert_eq!(sem("1.10"), SemVersion::new(1, 10, 0));
    assert_eq!(sem("2"), SemVersion::new(2, 0, 0));
}

#[test]
fn a_pre_release_and_build_metadata_are_kept() {
    let v = sem("1.21.60-beta.3+build.7");
    assert_eq!(v.pre_release, "beta.3");
    assert_eq!(v.build, "build.7");
    assert_eq!(v.to_string(), "1.21.60-beta.3+build.7");
}

#[test]
fn the_any_version_and_the_beta_literal_are_read() {
    assert!(sem("*").is_any());
    assert_eq!(sem("*").to_string(), "*");
    // The literal "beta" is the full 9999.9999.9999 sentinel, the newest version there is.
    let beta = sem("beta");
    assert_eq!((beta.major, beta.minor, beta.patch), (9999, 9999, 9999));
    assert_eq!(beta.pre_release, "beta");
}

#[test]
fn malformed_strings_are_rejected() {
    for text in [
        "",
        "abc",
        "1.",
        "1..2",
        "1.2.3.4",
        "-1.0.0",
        "1.0.0-",
        "1.0.0+",
        "1.0.0-a..b",
        "1.2.x",
        " 1.2.3",
        "70000.0.0",
    ] {
        assert_eq!(SemVersion::parse(text), None, "{text:?} is not a version");
    }
}

/// The game's semantic-version regex: a number is `0` or 1–5 digits
/// without a leading zero; a numeric pre-release identifier has no leading zero (an
/// alphanumeric one may start with `0`); the pre-release and the build come only after a
/// patch. Build identifiers may have leading zeros.
#[test]
fn the_engine_regex_rejects_leading_zeros_and_tags_without_a_patch() {
    for text in [
        "01.21.60",
        "1.021.0",
        "1.0.00",
        "00.0.0",
        "1.21.60-01",
        "1.2.3-beta.01",
        "100000.0.0",
        "1.2-beta",
        "1-beta",
        "1.2+build",
    ] {
        assert_eq!(SemVersion::parse(text), None, "{text:?} is not a version");
    }
    for (text, pre, build) in [
        ("1.21.60-0", "0", ""),
        ("1.21.60-0a", "0a", ""),
        ("1.21.60-00a.1", "00a.1", ""),
        ("1.21.60-x-y", "x-y", ""),
        ("1.2.3+001", "", "001"),
        ("0.0.0", "", ""),
        ("65535.0.0", "", ""),
    ] {
        let version = sem(text);
        assert_eq!(
            (version.pre_release.as_str(), version.build.as_str()),
            (pre, build),
            "{text}"
        );
    }
}

#[test]
fn an_array_of_three_numbers_is_a_version() {
    assert_eq!(
        SemVersion::from_json(&json("[1, 20, 0]")),
        Some(SemVersion::new(1, 20, 0))
    );
}

#[test]
fn an_array_truncates_reals() {
    assert_eq!(
        SemVersion::from_json(&json("[1.9, 20.5, 0.0]")),
        Some(SemVersion::new(1, 20, 0))
    );
}

#[test]
fn an_array_element_above_0xffff_is_rejected() {
    assert_eq!(SemVersion::from_json(&json("[1, 65536, 0]")), None);
    assert_eq!(SemVersion::from_json(&json("[1, 65536.5, 0]")), None);
    assert_eq!(
        SemVersion::from_json(&json("[1, 65535.5, 0]")),
        Some(SemVersion::new(1, u16::MAX, 0)),
        "truncated first"
    );
    assert_eq!(
        SemVersion::from_json(&json("[65535, 65535, 65535]")),
        Some(SemVersion::new(u16::MAX, u16::MAX, u16::MAX))
    );
}

#[test]
fn an_array_needs_exactly_three_non_negative_numbers() {
    for text in [
        "[1, 2]",
        "[1, 2, 3, 4]",
        "[1, -2, 3]",
        r#"[1, "2", 3]"#,
        "[1, true, 3]",
        "[1, null, 3]",
        "[-0.5, 0, 0]",
        "[1, -1.0, 0]",
        "[]",
    ] {
        assert_eq!(SemVersion::from_json(&json(text)), None, "{text}");
    }
}

#[test]
fn a_json_string_parses_as_a_string_and_other_values_are_rejected() {
    assert_eq!(
        SemVersion::from_json(&json(r#""1.2.3""#)),
        Some(SemVersion::new(1, 2, 3))
    );
    assert_eq!(SemVersion::from_json(&json("1")), None);
    assert_eq!(SemVersion::from_json(&json("{}")), None);
}
