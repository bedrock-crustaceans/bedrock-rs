//! Packs for the texture list stack tests: each built from in-line files or from a fixture
//! folder of the texture list family, with a manifest added, so a fixture holds only the files
//! its test is about.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::{Path, PathBuf};

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::texture_list::TextureListMode;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{OpenOptions, Pack, PackOrigin, PackStack, Resource};
use bedrock_addon::storage::PackPath;
use bedrock_addon_test_support::files_below;

/// The folder of the texture list family's fixture `name`.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/texture_list").join(name)
}

/// A format-2 manifest of a resource pack with UUID `n`; `subpacks` are folder names.
pub fn manifest(n: u128, subpacks: &[&str]) -> String {
    let subpacks: Vec<String> = subpacks
        .iter()
        .map(|folder| {
            format!(r#"{{ "folder_name": "{folder}", "name": "{folder}", "memory_tier": 0 }}"#)
        })
        .collect();
    format!(
        r#"{{
  "format_version": 2,
  "header": {{ "name": "pack {n}", "description": "", "uuid": "{}",
              "version": [1, 0, 0], "min_engine_version": [1, 21, 0] }},
  "modules": [{{ "type": "resources", "uuid": "{}", "version": [1, 0, 0] }}],
  "subpacks": [{}]
}}"#,
        uuid::Uuid::from_u128(n),
        uuid::Uuid::from_u128(n | 0xffff_0000_0000_0000_0000),
        subpacks.join(", "),
    )
}

/// A resource pack of `files` (path, bytes) with UUID `n`, opened as coming from `origin`; a
/// manifest is added unless `files` has one.
pub fn pack_of(n: u128, files: &[(&str, &[u8])], origin: PackOrigin) -> Pack {
    let mut all = Vec::new();
    if !files.iter().any(|(path, _)| *path == "manifest.json") {
        let manifest = manifest(n, &[]);
        all.push((
            PackPath::new("manifest.json").unwrap(),
            manifest.into_bytes(),
        ));
    }
    for (path, bytes) in files {
        all.push((PackPath::new(path).expect("a pack path"), bytes.to_vec()));
    }
    let options = OpenOptions {
        origin,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).unwrap_or_else(|error| panic!("pack {n}: {error}"))
}

/// The pack in the folder `dir`, with UUID `n`.
pub fn pack_in(dir: &Path, n: u128, origin: PackOrigin) -> Pack {
    let files = files_below(dir);
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    pack_of(n, &files, origin)
}

/// A resource stack of `packs`, the first on top.
pub fn stack_of(packs: Vec<Pack>) -> PackStack<Resource> {
    PackStack::<Resource>::of(packs, LoadOptions::default()).expect("resource packs")
}

/// A resource stack of in-line user packs, the first on top.
pub fn stack_of_files(packs: &[&[(&str, &[u8])]]) -> PackStack<Resource> {
    let packs = packs
        .iter()
        .enumerate()
        .map(|(n, files)| pack_of(n as u128 + 1, files, PackOrigin::User))
        .collect();
    stack_of(packs)
}

/// The index in the stack of the pack a finding names.
pub fn pack_index(finding: &Diagnostic) -> Option<usize> {
    finding
        .location
        .pack
        .as_ref()
        .and_then(bedrock_addon::pack::PackRef::index)
}

/// The list's path in a pack.
pub const FILE: &str = "textures/textures_list.json";

/// The one-pack stack of fixture `name`, the pack opened as coming from `origin`.
pub fn stack_from(name: &str, origin: PackOrigin) -> PackStack<Resource> {
    stack_of(vec![pack_in(&fixture_dir(name), 1, origin)])
}

/// The one-pack stack of fixture `name`, a user pack.
pub fn stack(name: &str) -> PackStack<Resource> {
    stack_from(name, PackOrigin::User)
}

/// The two-pack stack of fixture `name`: `pack0` on top of `pack1`.
pub fn stack2(name: &str) -> PackStack<Resource> {
    let dir = fixture_dir(name);
    stack_of(vec![
        pack_in(&dir.join("pack0"), 1, PackOrigin::User),
        pack_in(&dir.join("pack1"), 2, PackOrigin::User),
    ])
}

/// What the client does with the top pack's list.
pub fn mode(stack: &PackStack<Resource>) -> TextureListMode {
    stack.texture_lists().list_mode(0).unwrap().clone()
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
pub fn found(stack: &PackStack<Resource>) -> Vec<Found> {
    shown(stack.texture_lists().diagnostics())
}

pub fn at(code: &'static str, severity: Severity, place: &str) -> Found {
    (code, severity, place.to_owned())
}

/// About the list as a whole: a scalar root, an object root, or images the list omits.
pub fn about_the_list() -> Found {
    at("core/invalid_value", Severity::Info, "")
}
/// No file of the pack matches entry `index`.
pub fn not_found(index: usize) -> Found {
    at("core/texture_not_found", Severity::Info, &index.to_string())
}

/// The claims of the stack, each as the path and the claiming pack's stack index.
pub fn claims(stack: &PackStack<Resource>) -> Vec<(String, usize)> {
    stack
        .texture_lists()
        .claims()
        .into_iter()
        .map(|(location, claim)| (location.clone(), claim.stack_index))
        .collect()
}

pub fn claim(location: &str, stack_index: usize) -> (String, usize) {
    (location.to_owned(), stack_index)
}
