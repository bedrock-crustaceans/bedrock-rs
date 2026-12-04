//! Helpers of the credits tests.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_credits::Credits;

/// A credits file with one section of one discipline of one title, and a bare section.
pub const CREDITS: &str = r#"[
  { "section": "Mojang", "disciplines": [
    { "discipline": "Design", "titles": [
      { "title": "Game Designer", "names": ["A. Person", "B. Person"] } ] } ] },
  { "section": "Thanks" }
]"#;

/// `text` read as `credits/credits.json`; panics when the file is refused.
pub fn parse(text: &str) -> Document<Credits> {
    Credits::parse(
        &PackPath::from_static("credits/credits.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("a credits file")
}

/// A finding as `(code name, severity, text)`.
pub fn shown(diagnostic: &Diagnostic) -> (&'static str, Severity, String) {
    (
        diagnostic.code.id(),
        diagnostic.severity,
        diagnostic.code.to_string(),
    )
}

/// The findings of a document as `(code name, severity, text)`, in order.
pub fn texts(doc: &Document<Credits>) -> Vec<(&'static str, Severity, String)> {
    doc.diagnostics().iter().map(shown).collect()
}

/// The findings of a document as `(code name, severity)`, in order.
pub fn codes(doc: &Document<Credits>) -> Vec<(&'static str, Severity)> {
    doc.diagnostics()
        .iter()
        .map(|d| (d.code.id(), d.severity))
        .collect()
}
