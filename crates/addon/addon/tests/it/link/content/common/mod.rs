//! What the content link tests share beyond `link::common`: how a finding is compared, the
//! documents the worlds are built of, the options without the lints, and per source family the
//! world a test links.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Diagnostics, Kind, Phase, Severity};
use bedrock_addon::pack::LinkOptions;

#[cfg(feature = "block_server")]
pub mod block;
#[cfg(feature = "crafting_catalog")]
pub mod catalog;
#[cfg(feature = "item")]
pub mod item;
#[cfg(feature = "loot")]
pub mod loot;
#[cfg(feature = "recipe")]
pub mod recipe;
#[cfg(feature = "trade")]
pub mod trade;

/// The link options without the lints: what the game tells and the crate's informations that
/// are not lints.
pub const NO_LINTS: LinkOptions = LinkOptions {
    lints: false,
    client: true,
};

/// What a finding says: the code's name, the severity, the file, the JSON path, and the kind
/// and name of the reference in its detail (empty without one).
pub type Said = (&'static str, Severity, String, String, &'static str, String);

/// [`Said`] of one finding. Every finding of the pass is of the link phase.
pub fn said_of(finding: &Diagnostic) -> Said {
    assert_eq!(finding.phase, Phase::Link, "{finding:#?}");
    let (kind, id) = match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => (*kind, id.clone()),
        _ => ("", String::new()),
    };
    (
        finding.code.id(),
        finding.severity,
        finding
            .location
            .path
            .as_ref()
            .map_or_default(|path| path.as_str().to_owned()),
        finding.location.json_path.to_string(),
        kind,
        id,
    )
}

/// [`Said`] of every finding whose reference is of one of `kinds`, in order.
pub fn said(findings: &Diagnostics, kinds: &[&str]) -> Vec<Said> {
    findings
        .iter()
        .map(said_of)
        .filter(|said| kinds.contains(&said.4))
        .collect()
}

/// One expected finding, in the order of [`Said`].
pub fn one(
    code: &'static str,
    severity: Severity,
    file: &str,
    path: &str,
    kind: &'static str,
    id: &str,
) -> Said {
    (
        code,
        severity,
        file.to_owned(),
        path.to_owned(),
        kind,
        id.to_owned(),
    )
}

/// The vanilla text of a finding, as the game prints it; `None` for a finding of ours.
///
/// Asked of the kinds whose findings carried the game's sentence: an unresolved or invalid
/// reference, an invalid value, a rule with no effect, a missing member, a rejected document.
pub fn text(finding: &Diagnostic) -> Option<String> {
    matches!(
        finding.code.kind(),
        Kind::UnresolvedReference
            | Kind::InvalidReference
            | Kind::InvalidValue
            | Kind::NeverApplies
            | Kind::MissingRequired
            | Kind::Closing
    )
    .then(|| finding.vanilla())
    .flatten()
}

/// The hint of a finding's reference.
pub fn hint(finding: &Diagnostic) -> Option<bedrock_addon::diagnostic::ReferenceHint> {
    match finding.detail.as_deref()? {
        DiagnosticDetail::Reference { hint, .. } => hint.clone(),
        _ => None,
    }
}

/// A custom block `id` of format 1.26.20 with the JSON members `components`.
pub fn block(id: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:block": {{"description": {{"identifier": "{id}"}}, "components": {{{components}}}}}}}"#
    )
}

/// A custom item `id` of format 1.26.30 with the JSON members `components`.
pub fn item(id: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.30", "minecraft:item": {{"description": {{"identifier": "{id}"}}, "components": {{{components}}}}}}}"#
    )
}

/// A custom entity `id`.
pub fn entity(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.0", "minecraft:entity": {{"description": {{"identifier": "{id}", "is_spawnable": true, "is_summonable": true, "is_experimental": false}}, "components": {{}}}}}}"#
    )
}
