//! The fog documents the stack tests build from members, and a finding as one line.

use bedrock_addon_core::diagnostic::Diagnostic;

/// A document of `version` named `demo:fog` with `members` beside its description (`""` for
/// none).
pub fn doc(version: &str, members: &str) -> String {
    named(version, "demo:fog", members)
}

/// A document of `version` named `identifier`.
pub fn named(version: &str, identifier: &str, members: &str) -> String {
    let members = if members.is_empty() {
        String::new()
    } else {
        format!(", {members}")
    };
    format!(
        r#"{{"format_version": "{version}", "minecraft:fog_settings": {{"description": {{"identifier": "{identifier}"}}{members}}}}}"#
    )
}

/// One finding as a line: severity, code name, path and text.
pub fn line(f: &Diagnostic) -> String {
    let detail = f.detail.as_deref().map(ToString::to_string);
    format!(
        "{:?} {} {} {}{}",
        f.severity,
        f.code.id(),
        f.location.json_path,
        f.code,
        detail.unwrap_or_default()
    )
}
