//! The worlds of the script tests: behaviour packs with one script module, and the findings
//! their load tells.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::script::ScriptBundle;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, OpenOptions, Pack, PackOrigin, StackSet};
use bedrock_addon::storage::PackPath;
use uuid::Uuid;

use super::super::common::stacks_of;

/// The header UUID of the behaviour pack `n`.
pub fn header(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

/// The UUID of the script module of the behaviour pack `n`.
pub fn module(n: u128) -> Uuid {
    Uuid::from_u128(n + 1_000_000)
}

/// A behaviour pack `n` whose format-2 manifest has one script module with the members
/// `module_members` (JSON, after the version) and the `dependencies` (JSON), and the `files`.
pub fn script_pack(
    n: u128,
    module_members: &str,
    dependencies: &str,
    files: &[(&str, &str)],
) -> Pack {
    let manifest = format!(
        r#"{{
    "format_version": 2,
    "header": {{ "name": "bp {n}", "description": "", "uuid": "{}", "version": [1, 0, 0],
        "min_engine_version": [1, 21, 0] }},
    "modules": [{{ "type": "script", "uuid": "{}", "version": [1, 0, 0]{module_members} }}],
    "dependencies": [{dependencies}]
}}"#,
        header(n),
        module(n),
    );
    let mut all = vec![(
        PackPath::from_static("manifest.json"),
        manifest.as_bytes().to_vec(),
    )];
    for (path, text) in files {
        all.push((
            PackPath::new(path).expect("a path"),
            text.as_bytes().to_vec(),
        ));
    }
    let options = OpenOptions {
        origin: PackOrigin::User,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).expect("a pack")
}

/// The module members of an entry that names `scripts/main.js`.
pub const MAIN: &str = r#", "entry": "scripts/main.js""#;
/// A dependency on `@minecraft/server` 2.0.0.
pub const SERVER: &str = r#"{ "module_name": "@minecraft/server", "version": "2.0.0" }"#;

/// The world of the behaviour packs `packs`, the first on top.
pub fn world(packs: Vec<Pack>) -> StackSet {
    stacks_of(packs, Vec::new(), LoadOptions::default())
}

/// The world of one script pack with the entry `scripts/main.js` and the `dependencies`,
/// whose main file is `main`.
pub fn main_world(dependencies: &str, main: &str) -> StackSet {
    world(vec![script_pack(
        1,
        MAIN,
        dependencies,
        &[("scripts/main.js", main)],
    )])
}

/// One finding as the tests compare it: code, severity, file, JSON path.
pub type Told = (&'static str, Severity, String, String);

/// [`Told`] of each of `findings`.
pub fn told_of<'a>(findings: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Told> {
    findings
        .into_iter()
        .map(|f| {
            (
                f.code.id(),
                f.severity,
                f.location
                    .path
                    .as_ref()
                    .map_or(String::new(), |path| path.as_str().to_owned()),
                f.location.json_path.to_string(),
            )
        })
        .collect()
}

/// One expected finding.
pub fn told(code: &'static str, severity: Severity, file: &str, path: &str) -> Told {
    (code, severity, file.to_owned(), path.to_owned())
}

/// The findings of the top pack's script bundle.
pub fn loaded(set: &StackSet) -> Vec<Told> {
    let bundle: &ScriptBundle = &set.behavior.scripts()[0];
    told_of(bundle.findings())
}

/// What a link pass with `options` tells about a manifest or a script file.
pub fn about_scripts(set: &StackSet, options: LinkOptions) -> Vec<Told> {
    let linked = set.link_with(&options);
    told_of(linked.iter().filter(|finding| {
        finding.location.path.as_ref().is_some_and(|path| {
            path.as_str() == "manifest.json"
                || std::path::Path::new(path.as_str())
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("js"))
        })
    }))
}
