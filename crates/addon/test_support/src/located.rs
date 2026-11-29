//! Where a finding of a file read alone is placed.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackPath, PackRef};

/// Requires at least one finding, and every finding in the app-data pack's file `path`.
#[track_caller]
pub fn assert_located<'a>(findings: impl IntoIterator<Item = &'a Diagnostic>, path: &'static str) {
    let mut seen = 0;
    for finding in findings {
        seen += 1;
        assert_eq!(
            finding.location.path,
            Some(PackPath::from_static(path)),
            "{finding}"
        );
        assert_eq!(
            finding.location.pack,
            Some(PackRef::app_data()),
            "{finding}"
        );
    }
    assert!(seen > 0, "the text gives findings to place");
}

/// Reads `text` alone as the `T` file at `path`: whether it loaded, and its findings.
#[must_use]
pub fn read_alone<T: Content>(path: &'static str, text: &str) -> (bool, Vec<Diagnostic>) {
    let path = PackPath::from_static(path);
    match T::parse(&path, text.as_bytes(), &LoadContext::detached()) {
        Ok(document) => (true, document.diagnostics().iter().cloned().collect()),
        Err(rejected) => (false, rejected.diagnostics.iter().cloned().collect()),
    }
}
