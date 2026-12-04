//! The root of a document: the two members of the envelope, what is malformed input, the payload
//! key, and the raw path that reads the root struct from the whole text below the envelope check.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Severity, codes};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ComponentTable, Envelope, EnvelopeCheck, Family, Loaded, ParseCx, VersionStruct, Versioned,
    read_payload, write_payload,
};
use bedrock_addon_json::Extra;
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

use crate::versioning::common::{TOY_1_2_0, codes, load_toy, load_with, the_only_error};
use crate::versioning::toy::ToyComponent;
use crate::versioning::toy_variants::Uncounted;

/// The payload of a raw-path document.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct RawPayload {
    #[schema(default)]
    pub description: crate::versioning::toy::Description,
    #[schema(skip)]
    pub extra: Extra,
}

/// The root of a raw-path document: the struct is read from the whole text.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct RawRoot {
    #[schema(default)]
    pub format_version: String,
    #[schema(default, rename = "minecraft:toy")]
    pub toy: RawPayload,
    #[schema(skip)]
    pub extra: Extra,
}

impl Versioned for RawRoot {
    const VERSION: FormatVersion = FormatVersion::new(1, 0, 0);
}

impl VersionStruct for RawRoot {
    fn parse(
        payload: JsonSlice<'_>,
        cx: &ParseCx<'_>,
        d: &mut bedrock_addon_core::diagnostic::Diagnostics,
    ) -> Option<Self> {
        read_payload(payload, cx, d)
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

macro_rules! raw_family {
    ($name:ident, $module:ident, $check:expr) => {
        pub struct $name;
        pub mod $module {
            use super::*;
            bedrock_addon_core::version_chain! {
                family = $name;
                /// One raw struct.
                pub enum History {
                    V1_0_0(RawRoot),
                }
            }
        }
        impl Family for $name {
            const NAME: &'static str = "raw toy";
            const PAYLOAD_KEY: &'static str = "minecraft:toy";
            const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
            const ENVELOPE: Envelope = Envelope {
                check: $check,
                ..Envelope::DEFAULT
            };
            type Latest = RawRoot;
            type Beta = std::convert::Infallible;
            type Component = ToyComponent;
            type History = $module::History;
            fn components() -> &'static ComponentTable<Self> {
                &ComponentTable::EMPTY
            }
        }
    };
}

raw_family!(Raw, raw, EnvelopeCheck::Never);
raw_family!(
    RawBelow,
    raw_below,
    EnvelopeCheck::From(FormatVersion::new(1, 1, 0))
);

/// A toy document at `version` with a third root member.
fn with_a_third_member(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}}}, "third": 3}}"#
    )
}

#[test]
fn a_two_member_envelope_loads_its_payload() {
    let outcome = load_toy(TOY_1_2_0);
    assert!(
        matches!(outcome.value, Some(Loaded::Stable(_))),
        "{:?}",
        outcome.diagnostics
    );
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
    assert_eq!(outcome.original_version, FormatVersion::new(1, 2, 0));
}

#[test]
fn a_syntax_error_is_malformed_input_with_the_document_text() {
    let code = the_only_error(&load_toy(
        r#"{"format_version": "1.2.0", "minecraft:toy": {"#,
    ));
    assert!(code.is(&codes::DOCUMENT_JSON), "{code:?}");
}

const TOY: &str = r#"{"description": {"identifier": "demo:x"}}"#;

/// A syntax fault in a copy of a member that loses to a later one is the document's
/// fault: the game's parser reads the whole text, whichever copy it keeps.
#[test]
fn a_syntax_error_in_a_copy_that_loses_is_malformed_input() {
    for (faulty, inner) in [
        // The payload written twice, the first with the fault.
        (r#"{"description": {"identifier": tru}}"#, false),
        (r#"{"description": [1 2]}"#, false),
        (r#"{"description": {"identifier": }}"#, false),
        (r"[1,, 2]", false),
        (r#"{"a" 1}"#, false),
        // A member of the payload written twice.
        (r#"{"identifier": tru}"#, true),
        (r#"{"identifier": "demo:y" "x": 1}"#, true),
        (r"[1 2]", true),
    ] {
        let text = if inner {
            format!(
                r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": {faulty}, "description": {{"identifier": "demo:x"}}}}}}"#
            )
        } else {
            format!(
                r#"{{"format_version": "1.2.0", "minecraft:toy": {faulty}, "minecraft:toy": {TOY}}}"#
            )
        };
        let code = the_only_error(&load_toy(&text));
        assert!(code.is(&codes::DOCUMENT_JSON), "{text}: {code:?}");
    }
}

#[test]
fn a_well_formed_copy_that_loses_loses_in_silence() {
    let text = format!(
        r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": [1, 2]}}, "minecraft:toy": {TOY}}}"#
    );
    let outcome = load_toy(&text);
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
}

#[test]
fn a_root_that_is_not_an_object_is_malformed_input() {
    for text in [r"[1, 2]", r#""text""#, "3"] {
        let code = the_only_error(&load_toy(text));
        assert!(code.is(&codes::DOCUMENT_JSON), "{text}: {code:?}");
    }
}

#[test]
fn an_empty_or_null_file_is_an_empty_document() {
    for text in ["", "  \n", "// only a comment", "null"] {
        let code = the_only_error(&load_toy(text));
        assert!(code.id() == "core/empty_document", "{text:?}: {code:?}");
    }
}

#[test]
fn a_third_root_member_is_malformed_input_with_the_member_count_text() {
    let code = the_only_error(&load_toy(
        r#"{"format_version": "1.2.0", "minecraft:toy": {"description": {"identifier": "demo:x"}}, "other": 1}"#,
    ));
    assert!(code.is(&core_codes::DOCUMENT_MEMBER_COUNT), "{code:?}");
}

/// The item loader never counts the root's members; a third one
/// (`use_beta_features` included) is read by nothing: told, and neither rejects nor gates
/// the document. The counting envelope rejects the same text.
#[test]
fn a_third_root_member_passes_the_uncounted_envelope_and_fails_the_counted_one() {
    for third in [r#""other": 1"#, r#""use_beta_features": true"#] {
        let text = format!(
            r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}}}, {third}}}"#
        );
        let outcome = load_with::<Uncounted>(&text, &LoadContext::detached());
        assert!(
            matches!(outcome.value, Some(Loaded::Stable(_))),
            "{third}: {:?}",
            outcome.diagnostics
        );
        let found = codes(&outcome);
        // The game says nothing of it; the crate reports it as an information.
        assert_eq!(
            found,
            [(Code::from(&core_codes::UNRECOGNIZED_FIELD), Severity::Info)],
            "{third}"
        );
        assert!(the_only_error(&load_toy(&text)).is(&core_codes::DOCUMENT_MEMBER_COUNT));
    }
}

/// The uncounted envelope still reads the payload from under its key.
#[test]
fn the_uncounted_envelope_reads_the_payload_from_under_its_key() {
    let code = the_only_error(&load_with::<Uncounted>(
        r#"{"format_version": "1.2.0", "other": {}}"#,
        &LoadContext::detached(),
    ));
    assert_eq!(code, Code::from(&core_codes::MISSING_PAYLOAD));
}

#[test]
fn a_payload_under_another_key_is_a_payload_key_mismatch() {
    let code = the_only_error(&load_toy(
        r#"{"format_version": "1.2.0", "minecraft:other": {"description": {"identifier": "demo:x"}}}"#,
    ));
    // The game's own text for a payload under the wrong key.
    assert_eq!(
        code.to_string(),
        "The payload key does not match the expected one. Expected: 'minecraft:toy'. Actual: 'minecraft:other'."
    );
    assert_eq!(
        code,
        bedrock_addon_core::diagnostic::cereal::payload_key_mismatch(
            "minecraft:toy",
            "minecraft:other"
        )
    );
}

#[test]
fn the_raw_path_reads_the_root_struct_from_the_whole_text() {
    let outcome = load_with::<Raw>(
        r#"{"format_version": "1.0.0", "minecraft:toy": {"description": {"identifier": "demo:x"}}, "third": 3}"#,
        &LoadContext::detached(),
    );
    let Some(Loaded::Stable(root)) = &outcome.value else {
        panic!("loaded: {:?}", outcome.diagnostics);
    };
    assert_eq!(root.toy.description.identifier, "demo:x");
    assert!(
        outcome
            .diagnostics
            .unknown()
            .get(&bedrock_addon_json::JsonPath::new(), "third")
            .is_some(),
        "the third member is the root's own"
    );
    assert_eq!(
        codes(&outcome),
        [(
            Code::from(&core_codes::UNRECOGNIZED_FIELD),
            Severity::Warning
        )]
    );
}

#[test]
fn the_envelope_is_checked_from_the_family_minimum_on() {
    let below = load_with::<RawBelow>(&with_a_third_member("1.0.0"), &LoadContext::detached());
    assert!(
        below.value.is_some(),
        "raw below the minimum: {:?}",
        below.diagnostics
    );
    let code = the_only_error(&load_with::<RawBelow>(
        &with_a_third_member("1.2.0"),
        &LoadContext::detached(),
    ));
    assert!(code.id() == "core/document_member_count", "{code:?}");
}

/// `select` sorts `X-beta.n` below `X`, and so does the envelope minimum: a pre-release of the
/// minimum is read on the raw path.
#[test]
fn a_prerelease_of_the_envelope_minimum_is_below_the_minimum() {
    let prerelease = load_with::<RawBelow>(
        &with_a_third_member("1.1.0-beta.1"),
        &LoadContext::detached(),
    );
    assert!(
        prerelease.value.is_some(),
        "a pre-release of the minimum is raw: {:?}",
        prerelease.diagnostics
    );
}

/// The minimum itself and a pre-release of a later version are checked.
#[test]
fn the_envelope_minimum_and_a_prerelease_above_it_are_checked() {
    for version in ["1.1.0", "1.2.0-beta.1"] {
        let code = the_only_error(&load_with::<RawBelow>(
            &with_a_third_member(version),
            &LoadContext::detached(),
        ));
        assert!(
            code.id() == "core/document_member_count",
            "{version}: {code:?}"
        );
    }
}
