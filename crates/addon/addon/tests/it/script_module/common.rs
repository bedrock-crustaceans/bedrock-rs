//! Manifests written inline and the findings of their discovery, as the tests of this module
//! compare them.

use bedrock_addon::diagnostic::Diagnostics;
use bedrock_addon::families::script::{ScriptFiles, ScriptModule};
use bedrock_addon::load::LoadContext;
use bedrock_addon::storage::PackPath;

/// The language and entry members of a module that runs `scripts/main.js`.
pub const JS: &str = r#", "language": "javascript", "entry": "scripts/main.js""#;

/// A format-2 behaviour pack manifest named `pack` with one script module (UUID ending in
/// `module`, version 3.2.1) and the given module members and dependencies.
pub fn legacy(pack: &str, module: u8, module_members: &str, dependencies: &str) -> String {
    format!(
        r#"{{
  "format_version": 2,
  "header": {{ "name": "{pack}", "uuid": "11111111-1111-1111-1111-1111111111{module:02x}",
              "version": [1, 0, 0], "min_engine_version": [1, 21, 0] }},
  "modules": [ {{ "type": "script", "uuid": "22222222-2222-2222-2222-2222222222{module:02x}",
                 "version": [3, 2, 1]{module_members} }} ],
  "dependencies": [{dependencies}]
}}"#
    )
}

/// The script module of the manifest `text`, which must load and have one.
pub fn module(text: &str) -> ScriptModule {
    ScriptModule::parse(
        &PackPath::from_static("manifest.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("refused: {:?}", rejected.diagnostics))
    .into_value()
    .expect("a script module")
}

/// A finding as [`brief`] lists it: code, severity and JSON path.
pub type Brief = (String, &'static str, String);

/// `(code, severity, path)` of every finding.
pub fn brief(diagnostics: &Diagnostics) -> Vec<Brief> {
    diagnostics
        .iter()
        .map(|d| {
            (
                d.code.id().to_owned(),
                match d.severity {
                    bedrock_addon::diagnostic::Severity::Debug => "debug",
                    bedrock_addon::diagnostic::Severity::Info => "info",
                    bedrock_addon::diagnostic::Severity::Warning => "warning",
                    bedrock_addon::diagnostic::Severity::Error => "error",
                },
                d.location.json_path.to_string(),
            )
        })
        .collect()
}

/// One finding as [`brief`] lists it.
pub fn row(code: &str, severity: &'static str, path: &str) -> Brief {
    (code.to_owned(), severity, path.to_owned())
}

/// The files of a pack whose only script is `scripts/main.js`.
pub fn main_js() -> ScriptFiles {
    ScriptFiles::from_pack_paths(["manifest.json", "scripts/main.js"])
}
