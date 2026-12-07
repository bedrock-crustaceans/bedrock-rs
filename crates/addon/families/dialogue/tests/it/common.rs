//! What the dialogue tests share: loading one file on its own, and the registry the family's
//! loader makes of one pack's files (its fixture checked against `expected.json`).

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::path::{Path, PathBuf};

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Registry, Rejected};
use bedrock_addon_core::id::DialogueSceneTag;
use bedrock_addon_core::load::{LoadContext, LoadOptions, StackCx, WalkFile};
use bedrock_addon_core::pack_identity::{PackPath, PackSide, PackType};
use bedrock_addon_core::version::{CURRENT_COMMAND_VERSION, MinEngineVersion};
use bedrock_addon_family_dialogue::{
    Button, DialogueFile, DialogueScene, DialogueText, LOADER, StoredCommand,
};
use bedrock_addon_test_support::packs::stack_pack;

pub use crate::expected::{check_expected, expected, fixture_dir, fixture_text};

/// Every file below `dir`, by its path relative to `base`, `expected.json` left out.
fn files(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files(&path, base, out);
        } else {
            let relative = path.strip_prefix(base).unwrap().to_string_lossy();
            let relative = relative.replace('\\', "/");
            if relative != "expected.json" {
                out.push((relative, std::fs::read(&path).unwrap()));
            }
        }
    }
}

/// The registry the family's loader makes of one user behaviour pack (stack index 0, with
/// `min_engine_version` 1.26.20) holding `files`, in this order. Every file must be one the
/// loader walks.
pub fn registry_of(files: Vec<(String, Vec<u8>)>) -> Registry<DialogueScene> {
    let cx = context();
    let parsed = files
        .into_iter()
        .map(|(path, bytes)| {
            let path = PackPath::new(&path).expect("a pack path");
            assert!(
                LOADER.walk.matches(&path).is_some(),
                "the loader does not walk {path:?}"
            );
            let file = WalkFile {
                pack: stack_pack(0, PackType::Behavior),
                side: PackSide::Behavior,
                path: path.clone(),
                key: path,
                bytes: bytes.into(),
            };
            (LOADER.parse)(&file, &cx)
        })
        .collect();
    (LOADER.combine)(parsed, &StackCx::new(&LoadOptions::default(), &[]))
}

/// The registry of one pack whose only file is `dialogue/a.json` with `text`.
pub fn registry_of_one(text: &str) -> Registry<DialogueScene> {
    registry_of(vec![(
        "dialogue/a.json".to_owned(),
        text.as_bytes().to_vec(),
    )])
}

/// Loads the one-pack fixture `name` through the family's loader and checks it against its
/// `expected.json`; the registry, for further checks.
#[track_caller]
pub fn load_fixture(name: &str) -> Registry<DialogueScene> {
    let dir = fixture_dir(name);
    let mut found = Vec::new();
    files(&dir, &dir, &mut found);
    let registry = registry_of(found);
    check_expected(name, &registry, &expected(name));
    registry
}

/// The effective scene `tag` of a registry.
#[track_caller]
pub fn scene<'r>(registry: &'r Registry<DialogueScene>, tag: &str) -> &'r Document<DialogueScene> {
    registry
        .get(&DialogueSceneTag::parse(tag))
        .unwrap_or_else(|| panic!("no scene {tag}"))
}

/// A behaviour-pack context with `min_engine_version` 1.26.70, no toggles.
pub fn context() -> LoadContext {
    context_at(Some(MinEngineVersion::new(1, 26, 70)))
}

/// A behaviour-pack context with this `min_engine_version`.
pub fn context_at(min_engine_version: Option<MinEngineVersion>) -> LoadContext {
    LoadContext::for_pack(
        &LoadOptions::default(),
        LoadContext::detached().pack_uuid,
        PackType::Behavior,
        min_engine_version,
        false,
    )
}

/// Loads `text` as a dialogue file at `path`.
pub fn load(path: &str, text: &str) -> Result<Document<DialogueFile>, Rejected> {
    DialogueFile::parse(
        &PackPath::new(path).expect("a pack path"),
        text.as_bytes(),
        &context(),
    )
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads(text: &str) -> Document<DialogueFile> {
    match load("dialogue/a.json", text) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Loads `text` and requires it to be rejected.
#[track_caller]
pub fn rejected(text: &str) -> Diagnostics {
    match load("dialogue/a.json", text) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The code names of `diagnostics` at `severity`.
pub fn names(diagnostics: &Diagnostics, severity: Severity) -> Vec<&'static str> {
    diagnostics
        .iter()
        .filter(|d| d.severity == severity)
        .map(|d| d.code.id())
        .collect()
}

/// A plain text.
pub fn plain(text: &str) -> DialogueText {
    DialogueText::Plain(text.to_owned())
}

/// A command at the current command version, the one a pack at the engine version gets.
pub fn command(raw: &str) -> StoredCommand {
    StoredCommand {
        version: CURRENT_COMMAND_VERSION,
        raw: raw.to_owned(),
    }
}

/// A file of version 1.14.0 with these scenes (JSON objects, comma-separated).
pub fn file_of(scenes: &str) -> String {
    format!(r#"{{"format_version": "1.14.0", "minecraft:npc_dialogue": {{"scenes": [{scenes}]}}}}"#)
}

/// The one loaded scene of a file of the one scene `scene`, and the file's findings.
#[track_caller]
pub fn one_scene(scene: &str) -> (DialogueScene, Diagnostics) {
    let document = loads(&file_of(scene));
    assert_eq!(document.scenes.len(), 1, "{:#?}", document.diagnostics());
    (document.scenes[0].clone(), document.diagnostics().clone())
}

/// A scene `a` with these buttons (JSON, comma-separated), and the file's findings.
#[track_caller]
pub fn with_buttons(buttons: &str) -> (DialogueScene, Diagnostics) {
    one_scene(&format!(
        r#"{{"scene_tag": "a", "text": "x", "buttons": [{buttons}]}}"#
    ))
}

/// `n` buttons named `b0`, `b1`, … (JSON, comma-separated).
pub fn named_buttons(n: usize) -> String {
    (0..n)
        .map(|i| format!(r#"{{"name": "b{i}"}}"#))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The buttons of the scene `tag` of a registry.
#[track_caller]
pub fn buttons_of<'s>(registry: &'s Registry<DialogueScene>, tag: &str) -> &'s [Button] {
    scene(registry, tag).buttons.as_deref().expect("buttons")
}

/// The texts of the error-level findings.
pub fn error_texts(diagnostics: &Diagnostics) -> Vec<String> {
    diagnostics
        .at_least(Severity::Error)
        .map(|d| d.code.to_string())
        .collect()
}

/// The texts of the kept errors (the game's lines after which the scene loads).
pub fn kept_error_texts(diagnostics: &Diagnostics) -> Vec<String> {
    diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error && d.kept)
        .map(|d| d.code.to_string())
        .collect()
}

/// The code and JSON path of every finding, in order.
pub fn codes_at(diagnostics: &Diagnostics) -> Vec<(&'static str, String)> {
    diagnostics
        .iter()
        .map(|d| (d.code.id(), d.location.json_path.to_string()))
        .collect()
}

/// A code and a JSON path, as [`codes_at`] lists them.
pub fn at(code: &'static str, json_path: &str) -> (&'static str, String) {
    (code, json_path.to_owned())
}

/// A button without a name.
pub const NO_NAME: &str = "JSON: a.json has an error: \n Each button needs a 'name' field, was not found. Skipping button...";

/// A button with both commands and a URL.
pub const BOTH: &str = "JSON: a.json has an error: \n Each button supports either a 'commands' array or a URL to give it functionality, not both. Skipping button...";

/// What a file of this `format_version` JSON does: `Ok(version)` or the error's code name.
#[track_caller]
pub fn version_outcome(written: &str) -> Result<String, &'static str> {
    let text =
        format!(r#"{{"format_version": {written}, "minecraft:npc_dialogue": {{"scenes": []}}}}"#);
    match load("dialogue/a.json", &text) {
        Ok(document) => Ok(document.format_version.to_string()),
        Err(rejected) => {
            assert_eq!(rejected.diagnostics.len(), 1, "{written}");
            let error = rejected.diagnostics.first_error().expect("an error");
            assert_eq!(
                error.location.json_path.to_string(),
                "format_version",
                "{written}"
            );
            Err(error.code.id())
        }
    }
}
