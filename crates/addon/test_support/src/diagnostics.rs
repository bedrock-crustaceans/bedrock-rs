//! Findings as text and by code: what a test prints when it fails and what it asserts.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Kind, Severity};

/// One finding as a line: severity, code id, JSON path and text, each after one space.
pub fn line(f: &Diagnostic) -> String {
    format!(
        "{:?} {} {} {}",
        f.severity,
        f.code.id(),
        f.location.json_path,
        f.code
    )
}

/// The findings, one line each ([`line`](fn@line)).
pub fn lines(d: &Diagnostics) -> Vec<String> {
    d.iter().map(line).collect()
}

/// Requires no finding at warning level or above.
#[track_caller]
pub fn clean(d: &Diagnostics) {
    let found: Vec<_> = d.at_least(Severity::Warning).collect();
    assert!(found.is_empty(), "{}", lines(d).join("\n"));
}

/// Requires no finding of `kind`.
#[track_caller]
pub fn none_of_kind(d: &Diagnostics, kind: Kind) {
    assert!(
        d.iter().all(|f| f.kind() != kind),
        "{}",
        lines(d).join("\n")
    );
}

/// The findings at error level.
pub fn errors(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.at_least(Severity::Error).collect()
}

/// The findings whose code id is `id`.
pub fn with_code<'a>(d: &'a Diagnostics, id: &str) -> Vec<&'a Diagnostic> {
    d.iter().filter(|f| f.code.id() == id).collect()
}
