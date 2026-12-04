//! The block-culling documents the stack tests build.

/// A document at `version` naming `identifier` with `rules` (the elements of the array).
pub fn document(version: &str, identifier: &str, rules: &[&str]) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:block_culling_rules": {{"description": {{"identifier": "{identifier}"}}, "rules": [{}]}}}}"#,
        rules.join(", ")
    )
}
