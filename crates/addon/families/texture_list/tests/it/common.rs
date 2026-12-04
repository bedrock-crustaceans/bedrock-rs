//! Helpers of the texture list tests: one pack's files read through the family's own loader,
//! and what it made of them. A fixture is a folder of one pack's files below its root.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::load::{
    ListedFile, LoadContext, LoadOptions, StackCx, StackPack, WalkFile,
};
use bedrock_addon_core::pack_identity::{PackOrigin, PackPath, PackSide, PackType};
use bedrock_addon_family_texture_list::{LOADER, TextureList, TextureListMode, TextureLists};
use bedrock_addon_test_support::files_below;
use bedrock_addon_test_support::packs::stack_pack;

/// The list's path in a pack.
pub const FILE: &str = "textures/textures_list.json";
/// The texture most fixtures list.
pub const A: &str = "textures/blocks/a";

/// The folder of fixture `name`.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name)
}

/// The files of fixture `name`, as `(path in the pack, bytes)`, sorted.
pub fn fixture_files(name: &str) -> Vec<(String, Vec<u8>)> {
    files_below(&fixture_dir(name))
}

/// The bytes of `file` of fixture `name`.
pub fn fixture_file(name: &str, file: &str) -> Vec<u8> {
    let path = fixture_dir(name).join(file);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The texture lists the family's loader makes of one user pack of `files` (path, bytes): the
/// pack's listing is every file, and the loader reads the files its walk takes.
pub fn load(files: &[(&str, &[u8])]) -> TextureLists {
    let mut files = files.to_vec();
    // The stack lists and walks a pack bytewise by path.
    files.sort_by_key(|(path, _)| *path);
    let cx = LoadContext::detached();
    let pack = stack_pack(0, PackType::Resource);
    let listed = files.iter().map(|(path, _)| {
        let path = PackPath::new(path).expect("a pack path");
        ListedFile {
            key: path.clone(),
            path,
        }
    });
    let entry = StackPack::new(pack.clone(), PackOrigin::User, cx.clone()).with_files(listed);
    let parsed = files
        .iter()
        .filter_map(|(path, bytes)| {
            let path = PackPath::new(path).expect("a pack path");
            LOADER.walk.matches_in(&path, &cx)?;
            let file = WalkFile {
                pack: pack.clone(),
                side: PackSide::Resource,
                key: path.clone(),
                path,
                bytes: bytes::Bytes::copy_from_slice(bytes),
            };
            Some((LOADER.parse)(&file, &cx))
        })
        .collect();
    let options = LoadOptions::default();
    let packs = [entry];
    (LOADER.combine)(parsed, &StackCx::new(&options, &packs))
}

/// The texture lists of fixture `name`, one user pack.
pub fn load_fixture(name: &str) -> TextureLists {
    let files = fixture_files(name);
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    load(&files)
}

/// What the client does with the pack's list.
pub fn mode(lists: &TextureLists) -> TextureListMode {
    lists.list_mode(0).expect("the pack's mode").clone()
}

/// List mode with `entries`.
pub fn list(entries: &[&str]) -> TextureListMode {
    TextureListMode::List {
        entries: entries.iter().map(|entry| (*entry).to_owned()).collect(),
    }
}

/// The pack's list document.
pub fn document(lists: &TextureLists) -> &TextureList {
    lists.lists.first().expect("a list").value()
}

/// A list read from `text` on its own, with what reading it found.
pub fn read(text: &[u8]) -> (TextureList, Diagnostics) {
    let mut findings = Diagnostics::default();
    let list = TextureList::read(Some(text), &mut findings);
    (list, findings)
}

/// The list of fixture `name` and the list of its subpack `hi`, each read on its own with its
/// findings; a file the fixture lacks reads as a missing list.
pub fn base_and_subpack(name: &str) -> ((TextureList, Diagnostics), (TextureList, Diagnostics)) {
    let read = |file: &str| {
        let bytes = std::fs::read(fixture_dir(name).join(file)).ok();
        let mut findings = Diagnostics::default();
        let list = TextureList::read(bytes.as_deref(), &mut findings);
        (list, findings)
    };
    (read(FILE), read(&format!("subpacks/hi/{FILE}")))
}

/// One finding as the tests compare it: code, severity and place (`<file>:` first when it is
/// not the list).
pub type Found = (&'static str, Severity, String);

pub fn shown<'a>(findings: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Found> {
    findings
        .into_iter()
        .map(|f| {
            let file = f.location.path.as_ref().map_or("", |path| path.as_str());
            let place = f.location.json_path.to_string();
            let at = if file == FILE {
                place
            } else {
                format!("{file}:{place}")
            };
            (f.code.id(), f.severity, at)
        })
        .collect()
}

/// Every finding of the group.
pub fn found(lists: &TextureLists) -> Vec<Found> {
    shown(lists.diagnostics())
}

pub fn at(code: &'static str, severity: Severity, place: &str) -> Found {
    (code, severity, place.to_owned())
}

// Every finding about the list is the crate's own information (the client logs nothing about
// its list), but the base-game pack's line, which is the game's developer-log line.

/// The file is no strict JSON.
pub fn syntax() -> Found {
    at("core/syntax", Severity::Info, "")
}
/// About the list as a whole: a scalar root, an object root, or images the list omits.
pub fn about_the_list() -> Found {
    at("core/invalid_value", Severity::Info, "")
}
/// About entry `index`: no string, an extension, not normalised, or outside `textures/`.
pub fn about_entry(index: usize) -> Found {
    at("core/invalid_value", Severity::Info, &index.to_string())
}
/// No file of the pack matches entry `index`.
pub fn not_found(index: usize) -> Found {
    at("core/texture_not_found", Severity::Info, &index.to_string())
}

/// The claims of the group, each as the path and the claiming pack's stack index.
pub fn claims(lists: &TextureLists) -> Vec<(String, usize)> {
    lists
        .claims()
        .iter()
        .map(|(location, claim)| (location.clone(), claim.stack_index))
        .collect()
}

pub fn claim(location: &str, stack_index: usize) -> (String, usize) {
    (location.to_owned(), stack_index)
}
