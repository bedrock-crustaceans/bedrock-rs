//! Helpers the versioning tests share: loading a text as a family, the findings of an outcome,
//! and the toy documents most tests start from.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::{Family, LoadOutcome, Loaded, load};
use bedrock_addon_json::JsonSlice;

use crate::versioning::toy::{Toy, Toy120};

/// A toy document at `1.2.0` that loads without a finding.
pub const TOY_1_2_0: &str =
    r#"{"format_version": "1.2.0", "minecraft:toy": {"description": {"identifier": "demo:x"}}}"#;

/// A toy document at the `beta` literal, with the beta struct's own member.
pub const BETA_TOY: &str = r#"{"format_version": "beta", "minecraft:toy": {"description": {"identifier": "demo:x"}, "beta_only": true}}"#;

/// A toy beta document whose beta struct member is written as `null`.
pub const BETA_TOY_WITH_A_NULL: &str = r#"{"format_version": "beta", "minecraft:toy": {"description": {"identifier": "demo:x"}, "beta_only": null}}"#;

pub fn load_with<F: Family>(text: &str, cx: &LoadContext) -> LoadOutcome<F> {
    load::<F>(JsonSlice::new(text), cx)
}

pub fn load_toy(text: &str) -> LoadOutcome<Toy> {
    load_with::<Toy>(text, &LoadContext::detached())
}

/// A detached context with the Beta APIs toggle on.
pub fn beta_cx() -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.beta_apis = true;
    cx
}

/// A toy document at `version` (a string) with `payload` under the payload key.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:toy": {payload}}}"#)
}

/// A toy document whose `format_version` is the JSON `version`, written as given.
pub fn toy_at(version: &str) -> String {
    format!(
        r#"{{"format_version": {version}, "minecraft:toy": {{"description": {{"identifier": "demo:x"}}}}}}"#
    )
}

/// The newest struct a toy load gave; panics on anything else.
pub fn latest(outcome: &LoadOutcome<Toy>) -> &Toy120 {
    match &outcome.value {
        Some(Loaded::Stable(toy)) => toy,
        other => panic!("a stable value, not {other:?}: {:?}", outcome.diagnostics),
    }
}

/// The codes of an outcome, in order, with their severities.
pub fn codes<F: Family>(outcome: &LoadOutcome<F>) -> Vec<(Code, Severity)> {
    outcome
        .diagnostics
        .iter()
        .map(|d| (d.code.clone(), d.severity))
        .collect()
}

/// The one error of a rejected outcome.
pub fn the_only_error<F: Family>(outcome: &LoadOutcome<F>) -> Code {
    assert!(outcome.value.is_none(), "the document is rejected");
    let errors: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 1, "one error: {:?}", outcome.diagnostics);
    errors[0].code.clone()
}

/// Whether the document loaded, and every finding as (code name, severity, path).
pub fn codes_at<F: Family>(outcome: &LoadOutcome<F>) -> (bool, Vec<(String, Severity, String)>) {
    let found = outcome
        .diagnostics
        .iter()
        .map(|d| {
            let name: String = d.code.id().to_owned();
            (name, d.severity, d.location.json_path.to_string())
        })
        .collect();
    (outcome.value.is_some(), found)
}

/// The paths of `diagnostics`, which must all be the information that a `null` was read as absent
/// (N1).
pub fn read_as_absent(diagnostics: &Diagnostics) -> Vec<String> {
    diagnostics
        .iter()
        .map(|d| {
            assert!(
                d.severity == Severity::Info && d.is(&codes::VALUE_REWRITTEN),
                "{d:?}"
            );
            d.location.json_path.to_string()
        })
        .collect()
}

/// The text of `text` under a finding's span.
pub fn under_span(text: &str, span: bedrock_addon_json::Span) -> &str {
    &text[span.offset as usize..(span.offset + span.len) as usize]
}
