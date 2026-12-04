//! The size limit of a Minecraft Document's JSON text, lowered on the context in these tests.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;

use crate::versioning::common::{
    BETA_TOY_WITH_A_NULL, TOY_1_2_0, beta_cx, codes, load_with, the_only_error,
};
use crate::versioning::toy::Toy;
use crate::versioning::toy_variants::Document;
use bedrock_addon_core::load::LoadContext;

/// A context whose size limit is `bytes`.
fn limited_to(bytes: usize) -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.max_json_document_bytes = bytes;
    cx
}

/// A document above the limit is refused with exactly the too-large entry.
#[test]
fn a_document_input_refuses_a_text_above_the_limit() {
    let len = TOY_1_2_0.len();
    let refused = load_with::<Document>(TOY_1_2_0, &limited_to(len - 1));
    assert!(refused.value.is_none());
    assert_eq!(refused.diagnostics.len(), 1, "{:?}", refused.diagnostics);
    assert_eq!(
        refused.diagnostics.iter().next().unwrap().code,
        core_codes::DOCUMENT_TOO_LARGE.with([(len - 1).to_string()])
    );
}

/// From three quarters of the limit a size warning is given and the document loads.
#[test]
fn a_document_input_near_the_limit_loads_with_a_warning() {
    let near = load_with::<Document>(TOY_1_2_0, &limited_to(TOY_1_2_0.len()));
    assert!(near.value.is_some(), "{:?}", near.diagnostics);
    assert_eq!(
        codes(&near)
            .into_iter()
            .map(|(code, severity)| (code.id(), severity))
            .collect::<Vec<_>>(),
        [("core/document_nearly_too_large", Severity::Warning)]
    );
}

/// A family of the root reading has no size check.
#[test]
fn a_family_of_the_root_reading_has_no_size_check() {
    let outcome = load_with::<Toy>(TOY_1_2_0, &limited_to(TOY_1_2_0.len() - 1));
    assert!(outcome.value.is_some());
}

/// A JSON text is refused for its size before its `null` is read.
#[test]
fn a_json_text_is_refused_for_its_size_before_its_null_is_read() {
    let mut cx = beta_cx();
    cx.max_json_document_bytes = 40;
    let code = the_only_error(&load_with::<Document>(BETA_TOY_WITH_A_NULL, &cx));
    assert_eq!(
        code,
        core_codes::DOCUMENT_TOO_LARGE.with(["40"]),
        "{code:?}"
    );
}
