//! The packs of the texture-set stack tests: the fixtures of `families/texture_set`, each a
//! directory with one sub-directory per pack (or one pack root), and packs written in line.
//! The helpers add a manifest to each pack, so a fixture holds only what it is about.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::{Path, PathBuf};

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{OpenOptions, Pack, PackOrigin, PackStack, Resource};
use bedrock_addon::storage::PackPath;
use bedrock_addon_test_support::files_below;

/// The fixture folder `name` of the texture-set family.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/texture_set").join(name)
}

/// The bytes of `file` of fixture `name`.
pub fn fixture_file(name: &str, file: &str) -> Vec<u8> {
    let path = fixture_dir(name).join(file);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// A format-2 manifest with UUID `n` and one module of `module` type; `subpacks` are folder
/// names.
pub fn manifest(n: u128, module: &str, subpacks: &[&str]) -> String {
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
  "modules": [{{ "type": "{module}", "uuid": "{}", "version": [1, 0, 0] }}],
  "subpacks": [{}]
}}"#,
        uuid::Uuid::from_u128(n),
        uuid::Uuid::from_u128(n | 0xffff_0000_0000_0000_0000),
        subpacks.join(", "),
    )
}

/// A resource pack of `files` (path, bytes) with UUID `n`, opened as coming from `origin`.
pub fn pack_of(n: u128, files: &[(&str, &[u8])], origin: PackOrigin) -> Pack {
    let mut all = vec![(
        PackPath::new("manifest.json").unwrap(),
        manifest(n, "resources", &[]).into_bytes(),
    )];
    for (path, bytes) in files {
        all.push((PackPath::new(path).expect("a pack path"), bytes.to_vec()));
    }
    let options = OpenOptions {
        origin,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).unwrap_or_else(|error| panic!("pack {n}: {error}"))
}

/// The pack in the directory `dir`, with UUID `n`.
pub fn pack_in(dir: &Path, n: u128) -> Pack {
    let files = files_below(dir);
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    pack_of(n, &files, PackOrigin::User)
}

/// A resource stack of `packs`, the first on top.
pub fn stack_of(packs: Vec<Pack>) -> PackStack<Resource> {
    PackStack::<Resource>::of(packs, LoadOptions::default()).expect("resource packs")
}

/// The resource stack of the stack fixture `name` (`stack/<name>`): its packs `pack_a`,
/// `pack_b`, …, `pack_a` on top.
pub fn fixture_stack(name: &str) -> PackStack<Resource> {
    let dir = fixture_dir("stack").join(name);
    let mut packs: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    packs.sort();
    assert!(!packs.is_empty(), "{name} has no pack");
    let packs = packs
        .iter()
        .enumerate()
        .map(|(n, dir)| pack_in(dir, n as u128 + 1))
        .collect();
    stack_of(packs)
}

/// The resource stack of one pack, the root of the fixture `name`.
pub fn one_pack_stack(name: &str) -> PackStack<Resource> {
    stack_of(vec![pack_in(&fixture_dir(name), 1)])
}

/// A resource stack of in-line packs, the first on top.
pub fn stack_of_files(packs: &[&[(&str, &[u8])]]) -> PackStack<Resource> {
    let packs = packs
        .iter()
        .enumerate()
        .map(|(n, files)| pack_of(n as u128 + 1, files, PackOrigin::User))
        .collect();
    stack_of(packs)
}

/// What a test compares of a finding: the code's name, the severity, the place in the document
/// and the rendered text.
pub type Rendered = (&'static str, Severity, String, String);

/// Every finding of `diagnostics`, in order.
pub fn rendered<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Rendered> {
    diagnostics
        .into_iter()
        .map(|finding| {
            (
                finding.code.id(),
                finding.severity,
                finding.location.json_path.to_string(),
                finding.code.to_string(),
            )
        })
        .collect()
}

/// One expected finding.
pub fn finding(code: &'static str, severity: Severity, at: &str, text: &str) -> Rendered {
    (code, severity, at.to_owned(), text.to_owned())
}

/// The index in the stack of the pack a finding names.
pub fn pack_index(finding: &Diagnostic) -> Option<usize> {
    finding
        .location
        .pack
        .as_ref()
        .and_then(bedrock_addon::pack::PackRef::index)
}
