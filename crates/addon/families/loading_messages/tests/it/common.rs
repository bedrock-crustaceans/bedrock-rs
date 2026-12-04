//! Helpers of the loading messages tests.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_loading_messages::LoadingMessages;

/// A file with every list the game asks for.
pub const STAGES: &str = r#"{
  "beginner_loading_messages": ["b1", "b2"],
  "mid_game_loading_messages": ["m1"],
  "late_game_loading_messages": ["l1"],
  "realms_loading_messages": ["r1"],
  "addons_loading_messages": ["a1"],
  "creative_loading_messages": ["c1"],
  "editor_loading_messages": ["e1"]
}"#;

/// The text of the finding for a missing beginner list.
pub const BEGINNER_MISSING: &str =
    "Beginner messages are missing in ProgressTips::_parseLoadingMessages";

/// The text of the finding for the missing list `key`.
pub fn missing(key: &str) -> String {
    format!(
        "JSON passed to ProgressTips::_parseConditionalLoadingMessages does not contain messages of type: {key}"
    )
}

/// `text` read as `loading_messages.json`; panics when the file is refused.
pub fn parse(text: &str) -> Document<LoadingMessages> {
    LoadingMessages::parse(
        &PackPath::from_static("loading_messages.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("a loading messages file")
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
pub fn texts(doc: &Document<LoadingMessages>) -> Vec<(&'static str, Severity, String)> {
    doc.diagnostics().iter().map(shown).collect()
}

/// The findings of a document as `(code name, severity)`, in order.
pub fn codes(doc: &Document<LoadingMessages>) -> Vec<(&'static str, Severity)> {
    doc.diagnostics()
        .iter()
        .map(|d| (d.code.id(), d.severity))
        .collect()
}

/// The findings of a document as `(code name, severity, JSON path)`, in order.
pub fn located(doc: &Document<LoadingMessages>) -> Vec<(&'static str, Severity, String)> {
    doc.diagnostics()
        .iter()
        .map(|d| (d.code.id(), d.severity, d.location.json_path.to_string()))
        .collect()
}
