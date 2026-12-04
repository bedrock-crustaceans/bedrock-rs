//! The one step of the chain, `v1_16_100 → v1_21_30`: the identity, run over the payload and
//! over a document `parse_as_written` gave.

use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::testing::{Checks, Run, step_output};
use bedrock_addon_family_texture_set::TextureSet;
use bedrock_addon_family_texture_set::history::{self, v1_16_100};
use bedrock_addon_json::{JsonPath, Value};

use crate::common::{doc, parse, stone_path as path};

/// The identity step invents no `metalness_emissive_roughness_subsurface`, keeps `color` and
/// reports nothing.
#[test]
fn the_step_keeps_the_color_and_invents_no_mers() {
    let input: Value = bedrock_addon_json::from_str_jsonc(r#"{"color": "stone"}"#).unwrap();
    let out = step_output::<v1_16_100::TextureSet>(&input, Run::default(), &Checks::default())
        .expect("the step runs");
    let payload = out.payload.as_object().expect("the payload is an object");
    assert!(!payload.contains_key("metalness_emissive_roughness_subsurface"));
    assert_eq!(payload.get("color").and_then(Value::as_str), Some("stone"));
    assert!(out.diagnostics.is_empty());
}

/// Upgrading the document `parse_as_written` gave is what `parse` gives for the file.
#[test]
fn upgrading_a_1_16_100_document_gives_what_parse_gives() {
    let old = doc(
        "1.16.100",
        r##""color": "stone", "metalness_emissive_roughness": "#102030""##,
    );
    let written =
        TextureSet::parse_as_written(&path(), old.as_bytes(), &LoadContext::detached()).unwrap();
    let upgraded = history::upgrade(written, &LoadContext::detached()).unwrap();
    assert!(upgraded.version().upgraded);
    assert_eq!(*upgraded.value(), parse(&old));
    assert_eq!(upgraded.metalness_emissive_roughness_subsurface, None);
}

/// An unknown member put in the table of a document as written (an edit) is upgraded with its
/// object.
#[test]
fn upgrade_keeps_the_unknown_members_of_the_document_as_written() {
    let old = doc("1.16.100", r#""color": "stone""#);
    let mut written =
        TextureSet::parse_as_written(&path(), old.as_bytes(), &LoadContext::detached()).unwrap();
    let payload = JsonPath::of_keys(["minecraft:texture_set"]);
    written
        .unknown_mut()
        .put(&payload, "zz_payload", Value::from(1i64));
    let expected = written.unknown().clone();
    let upgraded = history::upgrade(written, &LoadContext::detached()).unwrap();
    assert_eq!(upgraded.unknown(), &expected);
}
