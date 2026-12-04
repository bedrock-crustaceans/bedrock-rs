//! What the render controller stack tests share: a finding as one line, counting findings by
//! code, and the documents built from members.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};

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

/// How many findings have code `name` and `severity`.
pub fn count(d: &Diagnostics, name: &str, severity: Severity) -> usize {
    d.iter()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .count()
}

/// A file at 1.8.0 holding `controllers` (the members of `render_controllers`).
pub fn file(controllers: &str) -> String {
    format!(r#"{{"format_version": "1.8.0", "render_controllers": {{{controllers}}}}}"#)
}

/// A valid sibling.
pub const OK: &str =
    r#""controller.render.ok": {"geometry": "Geometry.default", "textures": ["Texture.default"]}"#;
