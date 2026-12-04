//! The source of the bytes: the stack marks a document that was a binary `\x7FMCB` one, which the
//! binary reader reads without the rules of a JSON text.

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::load::{DocumentSource, LoadContext};
use bedrock_addon_core::versioning::Loaded;

use crate::versioning::common::{
    BETA_TOY, BETA_TOY_WITH_A_NULL, TOY_1_2_0, beta_cx, load_with, the_only_error,
};
use crate::versioning::toy_variants::{Document, Sourced};

/// The item beta split reads the source: a base-game pack without the toggle loads a beta MCB
/// document (the game's own gate) and not a beta JSON one (the toggle alone).
#[test]
fn a_family_chooses_its_beta_gate_by_the_source_of_the_bytes() {
    let mut json = LoadContext::detached();
    json.is_base_game_pack = true;
    assert_eq!(
        the_only_error(&load_with::<Sourced>(BETA_TOY, &json)),
        Code::from(&core_codes::BETA_DOCUMENTS)
    );
    let mut mcb = json.clone();
    mcb.source = DocumentSource::Mcb;
    let outcome = load_with::<Sourced>(BETA_TOY, &mcb);
    assert!(
        matches!(outcome.value, Some(Loaded::Beta(_))),
        "{:?}",
        outcome.diagnostics
    );
}

/// An MCB source is read by the binary reader (kind 0): no null rule and no JSON size check.
#[test]
fn an_mcb_source_has_no_null_rule_and_no_size_check() {
    let mut mcb = beta_cx();
    mcb.max_json_document_bytes = 40;
    mcb.source = DocumentSource::Mcb;
    let outcome = load_with::<Document>(BETA_TOY_WITH_A_NULL, &mcb);
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
}

/// From an MCB file there is no JSON text to look past.
#[test]
fn an_mcb_source_has_no_content_after_its_root() {
    let mut mcb = LoadContext::detached();
    mcb.source = DocumentSource::Mcb;
    let binary = load_with::<Document>(&format!("{TOY_1_2_0} x"), &mcb);
    assert!(binary.value.is_some(), "{:?}", binary.diagnostics);
}
