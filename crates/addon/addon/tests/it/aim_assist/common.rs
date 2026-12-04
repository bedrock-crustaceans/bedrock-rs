//! Helpers of the aim-assist stack tests: documents as text, and the findings of a stack's group.

use bedrock_addon::diagnostic::{Diagnostic, Severity};

/// `(code name, JSON path, message)` of each error.
pub fn errors<'a>(
    d: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, String, String)> {
    d.into_iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| {
            (
                f.code.id(),
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect()
}

/// One expected finding.
pub fn finding(code: &'static str, path: &str, message: &str) -> (&'static str, String, String) {
    (code, path.to_owned(), message.to_owned())
}

/// A preset document at `version` with `members` (a JSON object's members).
pub fn preset_json(version: &str, members: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:aim_assist_preset": {{{members}}}}}"#)
}

/// A categories document at `version` with `categories` (the elements of the JSON array).
pub fn categories_json(version: &str, categories: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:aim_assist_categories": {{"categories": [{categories}]}}}}"#
    )
}

/// One category named `name` with `priorities` (a JSON object's members).
pub fn category(name: &str, priorities: &str) -> String {
    format!(r#"{{"name": "{name}", "priorities": {{{priorities}}}}}"#)
}
