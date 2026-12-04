//! What the rule modules of the resource data share: everything a finding says, and the hint of
//! a reference finding.

#![allow(dead_code, reason = "each rule module uses part of the helpers")]

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Phase, ReferenceHint, Severity};

/// Everything a finding says: code, severity, phase, pack, file, JSON path, and the kind and
/// the name of its reference (empty without one).
pub type Told = (
    &'static str,
    Severity,
    Phase,
    String,
    String,
    String,
    &'static str,
    String,
);

/// What `finding` says, as [`Told`].
pub fn told(finding: &Diagnostic) -> Told {
    let (kind, id) = match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => (*kind, id.clone()),
        _ => ("", String::new()),
    };
    (
        finding.code.id(),
        finding.severity,
        finding.phase,
        finding
            .location
            .pack
            .as_ref()
            .map_or_default(|pack| pack.name().to_owned()),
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

/// The hint of a reference finding, if it has one.
pub fn hint(finding: &Diagnostic) -> Option<&ReferenceHint> {
    match finding.detail.as_deref()? {
        DiagnosticDetail::Reference { hint, .. } => hint.as_ref(),
        _ => None,
    }
}
