//! The `format_version` of a document: what reads as a version on the root reading and on a
//! `MinecraftDocumentInput`, which struct it selects, and what is unsupported below the floor and
//! above the engine.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Kind, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    BelowFloor, ComponentTable, Envelope, Family, Loaded, file_version, load,
};
use bedrock_addon_json::JsonSlice;

use crate::versioning::common::{TOY_1_2_0, codes, load_toy, load_with, the_only_error, toy_at};
use crate::versioning::toy::{Toy120, ToyBeta, ToyComponent, v1_0_0, v1_1_0};
use crate::versioning::toy_variants::Document;

#[test]
fn an_unreadable_format_version_is_malformed() {
    for version in [
        "5",
        "null",
        "true",
        r#"{"a": 1}"#,
        "[1, 2]",
        "[1, 2, -3]",
        "[1, 2, 3.5]",
        "[1, 2, 4294967296]",
        r#""x.y""#,
        r#""01.2.0""#,
        r#""*""#,
    ] {
        let code = the_only_error(&load_toy(&toy_at(version)));
        assert_eq!(
            code,
            Code::from(&core_codes::MALFORMED_FORMAT_VERSION),
            "{version}"
        );
    }
}

#[test]
fn an_array_of_three_integers_is_a_version() {
    let outcome = load_toy(&toy_at("[1, 1, 0]"));
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(outcome.version.parsed_as, FormatVersion::new(1, 1, 0));
    assert_eq!(outcome.version.written, Some(FormatVersion::new(1, 1, 0)));
}

/// The game stores each element of an array version in 16 bits, so an element wraps modulo
/// 65 536, on either input.
#[test]
fn an_array_element_above_65535_is_truncated() {
    let text = toy_at("[1, 2, 70000]");
    let root = load_toy(&text);
    assert!(root.value.is_some(), "{:?}", root.diagnostics);
    assert_eq!(root.version.written, Some(FormatVersion::new(1, 2, 4464)));
    let document = load_with::<Document>(&text, &LoadContext::detached());
    assert!(document.value.is_some(), "{:?}", document.diagnostics);
    assert_eq!(
        document.version.written,
        Some(FormatVersion::new(1, 2, 4464))
    );
}

/// The game reads the version value with numbers as strings, so on the
/// document input `1` is 1.0.0 and `1.2` is 1.2.0.
#[test]
fn a_document_input_reads_a_number_as_its_text() {
    for (version, parsed) in [
        ("1", FormatVersion::new(1, 0, 0)),
        ("1.1", FormatVersion::new(1, 1, 0)),
        ("1.2", FormatVersion::new(1, 2, 0)),
    ] {
        let outcome = load_with::<Document>(&toy_at(version), &LoadContext::detached());
        assert!(
            outcome.value.is_some(),
            "{version}: {:?}",
            outcome.diagnostics
        );
        assert_eq!(outcome.version.written, Some(parsed), "{version}");
    }
}

/// The root reading keeps refusing a number where the document input reads its text.
#[test]
fn the_root_reading_refuses_a_number_format_version() {
    for version in ["1", "1.1", "1.2"] {
        assert_eq!(
            the_only_error(&load_toy(&toy_at(version))),
            Code::from(&core_codes::MALFORMED_FORMAT_VERSION),
            "{version} on the root reading"
        );
    }
}

/// A present value that gives no version is a malformed format version on the document
/// input, with no fallback.
#[test]
fn a_document_input_with_an_unreadable_version_is_malformed() {
    for version in [
        "null",
        "true",
        "{}",
        r#""*""#,
        r#""01.2.0""#,
        r#""1.2.3.4""#,
        "-1",
        "1e2",
        "01",
        "[1, 2]",
        "[1.0, 2, 0]",
        "[1, -2, 0]",
    ] {
        let code = the_only_error(&load_with::<Document>(
            &toy_at(version),
            &LoadContext::detached(),
        ));
        assert_eq!(
            code,
            Code::from(&core_codes::MALFORMED_FORMAT_VERSION),
            "{version}"
        );
    }
}

const TWO_ROOT_VERSIONS: &str = r#"{"format_version": "1.0.0", "format_version": "1.2.0", "minecraft:toy": {"description": {"identifier": "demo:x"}}}"#;

/// The game scans the file as written for the version: of two root `format_version` members
/// the first is the version, though the last one is the member that stands.
#[test]
fn a_document_input_takes_the_first_of_two_root_format_versions() {
    let document = load_with::<Document>(TWO_ROOT_VERSIONS, &LoadContext::detached());
    assert!(document.value.is_some(), "{:?}", document.diagnostics);
    assert_eq!(document.version.written, Some(FormatVersion::new(1, 0, 0)));
}

#[test]
fn the_root_reading_takes_the_last_of_two_root_format_versions() {
    let root = load_toy(TWO_ROOT_VERSIONS);
    assert_eq!(root.version.written, Some(FormatVersion::new(1, 2, 0)));
}

const A_VERSION_IN_THE_PAYLOAD_FIRST: &str = r#"{"minecraft:toy": {"format_version": "1.0.0", "description": {"identifier": "demo:x"}}, "format_version": "1.2.0"}"#;

/// `MinecraftDocumentInput::initAsJson` takes the version from the first textual
/// `"format_version"` of the file, wherever it is.
#[test]
fn a_document_input_reads_the_first_textual_format_version() {
    let document = load_with::<Document>(A_VERSION_IN_THE_PAYLOAD_FIRST, &LoadContext::detached());
    assert!(document.value.is_some(), "{:?}", document.diagnostics);
    assert_eq!(document.version.written, Some(FormatVersion::new(1, 0, 0)));
}

/// The root reading takes the root member, not a `format_version` written earlier inside the
/// payload.
#[test]
fn the_root_reading_takes_the_root_format_version_over_one_in_the_payload() {
    let root = load_toy(A_VERSION_IN_THE_PAYLOAD_FIRST);
    assert_eq!(root.version.written, Some(FormatVersion::new(1, 2, 0)));
}

/// A version found only inside the payload makes the document versioned: its root must
/// then hold exactly the version and the payload.
#[test]
fn a_version_found_only_inside_the_payload_makes_a_document_input_versioned() {
    let code = the_only_error(&load_with::<Document>(
        r#"{"minecraft:toy": {"format_version": "1.2.0", "description": {"identifier": "demo:x"}}}"#,
        &LoadContext::detached(),
    ));
    assert!(code.is(&core_codes::DOCUMENT_MEMBER_COUNT), "{code:?}");
}

#[test]
fn file_version_reads_the_envelope_without_loading() {
    assert_eq!(
        file_version(JsonSlice::new(TOY_1_2_0)),
        Some(FormatVersion::new(1, 2, 0))
    );
}

/// No version, the beta literal and a text that does not parse all give no stable version.
#[test]
fn file_version_is_none_without_a_stable_version() {
    assert_eq!(
        file_version(JsonSlice::new(r#"{"minecraft:toy": {}}"#)),
        None
    );
    assert_eq!(
        file_version(JsonSlice::new(r#"{"format_version": "beta"}"#)),
        None
    );
    assert_eq!(file_version(JsonSlice::new("[")), None);
}

/// A `-beta.N` pre-release is an ordinary version: no toggle, the struct below its release,
/// a `PrereleaseFormatVersion` info.
#[test]
fn a_prerelease_version_loads_by_the_struct_below_with_an_info() {
    let outcome = load_toy(&toy_at(r#""1.1.0-beta.2""#));
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert_eq!(
        codes(&outcome),
        [(
            core_codes::PRERELEASE_FORMAT_VERSION.with(["1.1.0-beta.2".to_owned()]),
            Severity::Info
        )]
    );
    assert_eq!(outcome.version.parsed_as, FormatVersion::new(1, 0, 0));
    assert!(!outcome.version.beta);
}

#[test]
fn below_the_floor_is_unsupported_naming_the_identifier_and_the_floor() {
    let code = the_only_error(&load_toy(&toy_at(r#""0.9.0""#)));
    // what, name, the floor
    assert_eq!(
        code,
        core_codes::USE_FORMAT_VERSION.with(["toy", "demo:x", "1.0.0"])
    );
}

/// An open-ended family takes every version up to the engine version.
#[test]
fn a_document_between_1_26_51_and_the_engine_version_loads() {
    for version in ["1.26.51", "1.26.60", "1.26.70"] {
        let outcome = load_toy(&toy_at(&format!(r#""{version}""#)));
        assert!(
            matches!(outcome.value, Some(Loaded::Stable(_))),
            "{version}: {:?}",
            outcome.diagnostics
        );
        assert_eq!(outcome.version.parsed_as, FormatVersion::new(1, 2, 0));
    }
}

#[test]
fn a_version_above_the_engine_has_no_parser() {
    let code = the_only_error(&load_toy(&toy_at(r#""1.26.71""#)));
    assert_eq!(code, core_codes::NO_PARSER_FOR_VERSION.with(["1.26.71"]));
}

/// The game's text prints the version as the input parsed it: a partial version gets its
/// zeros (`1.27` → `1.27.0`, as the game prints `1.26.0` for `1.26`), build metadata is
/// dropped; a pre-release keeps its text.
#[test]
fn the_no_parser_text_prints_the_version_as_parsed() {
    for (written, shown) in [
        (r#""1.27""#, "1.27.0"),
        (r#""1.27.0+build.5""#, "1.27.0"),
        (r#""1.27.0""#, "1.27.0"),
        (r#""1.27.0-rc.1""#, "1.27.0-rc.1"),
    ] {
        assert_eq!(
            the_only_error(&load_toy(&toy_at(written))),
            core_codes::NO_PARSER_FOR_VERSION.with([shown.to_string()]),
            "{written}"
        );
    }
}

/// A family below whose floor the game's loader has no parser at all.
pub struct Floored;

pub mod floored {
    use super::*;
    bedrock_addon_core::version_chain! {
        family = Floored;
        /// The toy's chain for the floored family.
        pub enum History {
            V1_0_0(v1_0_0::Toy),
            V1_1_0(v1_1_0::Toy),
            V1_2_0(Toy120),
        }
        beta = Beta(ToyBeta);
    }
}

impl Family for Floored {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
    const ENVELOPE: Envelope = Envelope {
        below_floor: BelowFloor::NoParser,
        ..Envelope::DEFAULT
    };
    type Latest = Toy120;
    type Beta = ToyBeta;
    type Component = ToyComponent;
    type History = floored::History;
    fn components() -> &'static ComponentTable<Self> {
        &ComponentTable::EMPTY
    }
}

/// The `UnsupportedVersion` codes of a load.
fn unsupported<F: Family>(text: &str) -> Vec<Code> {
    load::<F>(JsonSlice::new(text), &LoadContext::detached())
        .diagnostics
        .iter()
        // By kind: every definition of an unsupported version.
        .filter(|d| d.code.kind() == Kind::UnsupportedVersion)
        .map(|d| d.code.clone())
        .collect()
}

/// `BelowFloor::NoParser`: the pipeline raises "no parser available" itself, the version
/// rendered as the text above the engine renders it (`no_parser_version`): the full triple,
/// a pre-release as written.
#[test]
fn below_the_floor_of_a_no_parser_family_is_no_parser_with_the_version_as_parsed() {
    for (written, shown) in [
        (r#""0.9.0""#, "0.9.0"),
        (r#""0.9""#, "0.9.0"),
        ("[0, 9, 0]", "0.9.0"),
        (r#""1.0.0-beta.1""#, "1.0.0-beta.1"),
    ] {
        assert_eq!(
            unsupported::<Floored>(&toy_at(written)),
            [core_codes::NO_PARSER_FOR_VERSION.with([shown])],
            "{written}"
        );
    }
}
