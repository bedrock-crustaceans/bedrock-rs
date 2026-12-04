//! `write_envelope`: the root a family writes around its payload, and the raw-text path that
//! writes the payload alone.

use bedrock_addon_core::document::NoBeta;
use bedrock_addon_core::id::kind;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Family, NoComponents, write_payload};
use bedrock_addon_json::Object;
use bedrock_addon_json::Value;

use super::common::*;

/// The toy struct on the raw-text path below 2.0.0: the family reads its root struct from the
/// whole document there.
mod raw_below_2 {
    use super::*;
    use bedrock_addon_core::versioning::{Envelope, EnvelopeCheck};

    pub struct RawGlintChain;

    bedrock_addon_core::version_chain! {
        family = RawGlintChain;
        pub enum History {
            V1_0_0(Glint),
        }
    }

    impl Family for RawGlintChain {
        const NAME: &'static str = "raw glint";
        const PAYLOAD_KEY: &'static str = "demo:glint";
        const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
        const ENVELOPE: Envelope = Envelope {
            check: EnvelopeCheck::From(FormatVersion::new(2, 0, 0)),
            ..Envelope::DEFAULT
        };
        type Latest = Glint;
        type Beta = NoBeta<kind::Block>;
        type Component = NoComponents;
        type History = History;
    }
}

fn text(value: &Value) -> String {
    bedrock_addon_json::to_text(value).unwrap()
}

#[test]
fn write_envelope_puts_the_version_first_and_the_payload_under_the_family_key() {
    use bedrock_addon_core::versioning::{__macro::document_json, write_envelope};
    use bedrock_addon_json::UnknownMembers;
    let payload = write_payload(&spark()).unwrap();
    let v = FormatVersion::new(1, 0, 0);
    let written =
        write_envelope::<by_macro::GlintChain>(v, payload.clone(), &UnknownMembers::default());
    assert_eq!(
        text(&written),
        document_json::<by_macro::GlintChain>(v, &payload).unwrap(),
        "the envelope the generated `History::to_json` writes"
    );
    let compact: String = text(&written).split_whitespace().collect();
    assert_eq!(
        compact,
        r#"{"format_version":"1.0.0","demo:glint":{"description":{"identifier":"demo:spark"},"level":3}}"#
    );
}

#[test]
fn write_envelope_writes_the_beta_version_as_beta() {
    use bedrock_addon_core::versioning::{BETA_VERSION, write_envelope};
    use bedrock_addon_json::UnknownMembers;
    let written = write_envelope::<by_macro::GlintChain>(
        BETA_VERSION,
        write_payload(&spark()).unwrap(),
        &UnknownMembers::default(),
    );
    let root = written.as_object().unwrap();
    assert_eq!(
        root.get("format_version").and_then(Value::as_str),
        Some("beta")
    );
}

#[test]
fn write_envelope_writes_the_root_extras_after_the_payload_in_their_order() {
    use bedrock_addon_core::versioning::write_envelope;
    use bedrock_addon_json::UnknownMembers;
    let extras: UnknownMembers = [
        ("zeta".to_owned(), Value::from(1)),
        ("alpha".to_owned(), Value::from(true)),
    ]
    .into_iter()
    .collect();
    let written = write_envelope::<by_macro::GlintChain>(
        FormatVersion::new(1, 0, 0),
        Value::Object(Object::new()),
        &extras,
    );
    let keys: Vec<&str> = written
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    assert_eq!(keys, ["format_version", "demo:glint", "zeta", "alpha"]);
}

#[test]
fn write_envelope_on_the_raw_text_path_is_the_payload_alone() {
    use bedrock_addon_core::versioning::{__macro::document_json, write_envelope};
    use bedrock_addon_json::UnknownMembers;
    let payload = write_payload(&spark()).unwrap();
    let extras: UnknownMembers = [("zeta".to_owned(), Value::from(1))].into_iter().collect();
    let below = FormatVersion::new(1, 0, 0);
    let written = write_envelope::<raw_below_2::RawGlintChain>(below, payload.clone(), &extras);
    assert_eq!(
        written, payload,
        "the payload is the root; nothing is added to it"
    );
    assert_eq!(
        text(&written),
        document_json::<raw_below_2::RawGlintChain>(below, &payload).unwrap()
    );
}

/// From the envelope check's version on, the envelope.
#[test]
fn write_envelope_writes_the_envelope_from_the_envelope_check_s_version_on() {
    use bedrock_addon_core::versioning::write_envelope;
    use bedrock_addon_json::UnknownMembers;
    let payload = write_payload(&spark()).unwrap();
    let extras: UnknownMembers = [("zeta".to_owned(), Value::from(1))].into_iter().collect();
    let at = FormatVersion::new(2, 0, 0);
    let enveloped = write_envelope::<raw_below_2::RawGlintChain>(at, payload.clone(), &extras);
    assert!(enveloped.as_object().unwrap().get("demo:glint").is_some());
}
