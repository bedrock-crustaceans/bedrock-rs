//! `FormatVersion` and what an envelope said about it.

use bedrock_addon_core::schema::Json;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput, SemVersion};
use bedrock_addon_test_support::json::strict as json;

use super::common::fv;

#[test]
/// The engine version is the game's current format version, where every open-ended slice
/// sequence of a family closes.
fn the_engine_version_is_the_current_release() {
    assert_eq!(ENGINE_VERSION, fv(1, 26, 60));
    assert_eq!(ENGINE_VERSION.to_string(), "1.26.60");
}

/// A struct holding a format version as a member.
#[derive(Debug, PartialEq, Json)]
struct Held {
    version: FormatVersion,
}

/// `text` read as a `Held`: its `version` member by `FormatVersion`'s own read.
fn held(text: &str) -> Result<Held, ()> {
    let value = bedrock_addon_json::from_str_jsonc(text).map_err(|_| ())?;
    let member = value
        .as_object()
        .and_then(|object| object.get("version"))
        .ok_or(())?;
    let version = bedrock_addon_core::schema::read_value::<FormatVersion>(member).ok_or(())?;
    Ok(Held { version })
}

#[test]
fn a_format_version_is_written_as_its_string_form() {
    let mut out = Vec::new();
    bedrock_addon_json::write_text(
        &Held {
            version: fv(1, 21, 60),
        },
        &mut out,
        bedrock_addon_json::WriteStyle {
            indent: bedrock_addon_json::Indent::Compact,
            trailing_newline: false,
        },
        bedrock_addon_json::Writing::REAL,
    )
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), r#"{"version":"1.21.60"}"#);
}

#[test]
fn a_format_version_reads_its_string_form_back() {
    let read: Held = held(r#"{"version":"1.21.60"}"#).unwrap();
    assert_eq!(read.version, fv(1, 21, 60));
    assert!(held(r#"{"version":"beta"}"#).is_err());
    assert!(held(r#"{"version":"one"}"#).is_err());
}

/// The member read is `SemVersion`'s: a partial version completes with zeros and a
/// pre-release tag is dropped; the array form `FormatVersionInput::from_json` takes is
/// refused, as is the beta literal.
#[test]
fn a_format_version_member_completes_a_partial_version_and_drops_the_pre_release() {
    let read = |text: &str| -> FormatVersion {
        held(&format!(r#"{{"version":"{text}"}}"#)).unwrap().version
    };
    assert_eq!(read("1.21"), fv(1, 21, 0));
    assert_eq!(read("1"), fv(1, 0, 0));
    assert_eq!(read("1.21.60-beta.3"), fv(1, 21, 60));
    assert!(held(r#"{"version":[1, 21, 60]}"#).is_err());
    let refused = FormatVersion::try_from("one".to_owned()).unwrap_err();
    assert_eq!(refused.text, "one");
    assert_eq!(
        refused.to_string(),
        "`one` is not a format version: expected a version string such as \"1.21.60\" \
         (missing numbers are 0, a pre-release tag is dropped)"
    );
}

#[test]
fn the_default_format_version_is_the_least() {
    assert_eq!(FormatVersion::default(), fv(0, 0, 0));
    assert_eq!(FormatVersion::default().max(fv(1, 19, 50)), fv(1, 19, 50));
}

#[test]
fn format_versions_order_by_their_numbers() {
    assert!(fv(1, 21, 60) < fv(1, 21, 100));
    assert!(fv(1, 26, 0) > fv(1, 21, 130));
}

#[test]
fn a_string_format_version_is_read() {
    let input = FormatVersionInput::parse("1.21.60").unwrap();
    assert_eq!(input.version, Some(fv(1, 21, 60)));
    assert!(!input.beta_literal);
    assert!(!input.prerelease);
}

#[test]
fn a_prerelease_format_version_is_an_ordinary_version_flagged_prerelease() {
    let input = FormatVersionInput::parse("1.21.60-beta.3").unwrap();
    assert_eq!(input.version, Some(fv(1, 21, 60)));
    assert!(input.prerelease);
    assert!(!input.beta_literal);
}

#[test]
fn the_beta_literal_has_no_version() {
    let input = FormatVersionInput::parse("beta").unwrap();
    assert_eq!(input.version, None);
    assert!(input.beta_literal);
    assert!(!input.prerelease);
}

#[test]
fn a_malformed_format_version_is_refused() {
    for text in ["abc", "*", "", "1.2.3.4"] {
        assert_eq!(FormatVersionInput::parse(text), None, "{text:?}");
    }
}

#[test]
fn a_json_format_version_takes_a_string_or_three_integers() {
    let read = |text: &str| FormatVersionInput::from_json(&json(text));
    assert_eq!(read(r#""1.20.80""#).unwrap().version, Some(fv(1, 20, 80)));
    assert_eq!(read("[1, 20, 80]").unwrap().version, Some(fv(1, 20, 80)));
    assert!(read(r#""beta""#).unwrap().beta_literal);
    // Integer-tagged, non-negative elements only; anything else is malformed
    for text in [
        "[1.0, 20, 80]",
        "[1, -20, 80]",
        "[1, 20]",
        "[1, 4294967296, 0]",
        "1.21",
        "true",
        "null",
        "{}",
    ] {
        assert_eq!(read(text), None, "{text}");
    }
}

/// The game stores each array element in 16 bits, so an element that fits `uint32` is taken
/// modulo 65 536.
#[test]
fn an_array_element_above_65535_is_truncated() {
    let read = |text: &str| FormatVersionInput::from_json(&json(text));
    assert_eq!(read("[1, 70000, 0]").unwrap().version, Some(fv(1, 4464, 0)));
    assert_eq!(
        read("[4294967295, 65536, 65535]").unwrap().version,
        Some(fv(65535, 0, 65535))
    );
}

/// `"9999.9999.9999-beta"` is the beta sentinel itself (the game spells it either way).
#[test]
fn the_spelled_out_beta_sentinel_is_the_beta_literal() {
    let input = FormatVersionInput::parse("9999.9999.9999-beta").unwrap();
    assert!(input.beta_literal);
    assert_eq!(input.version, None);
    // The game compares the numbers and the pre-release only: build metadata takes no
    // part.
    assert!(
        FormatVersionInput::parse("9999.9999.9999-beta+x")
            .unwrap()
            .beta_literal
    );
    assert!(
        !FormatVersionInput::parse("9999.9999.9999-beta.1")
            .unwrap()
            .beta_literal
    );
}

#[test]
fn a_format_version_converts_to_a_sem_version() {
    assert_eq!(SemVersion::from(fv(1, 2, 3)), SemVersion::new(1, 2, 3));
}
