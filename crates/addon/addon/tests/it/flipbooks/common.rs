//! Helpers of the flipbook stack tests: the pack trees of the fixtures the flipbook family keeps
//! (`stack/<name>/packs/<n>`, `link/<name>/packs/<n>`, `packs/0` the lowest pack), each pack given
//! a manifest, and the findings of what the stack gives.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::Path;

use bedrock_addon::diagnostic::Severity::Info;
use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::flipbooks::Flipbook;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{OpenOptions, Pack, PackOrigin, PackStack, Resource};
use bedrock_addon::storage::PackPath;
pub use bedrock_addon_test_support::files_below;

/// The file's path in a resource pack.
pub const FILE: &str = "textures/flipbook_textures.json";

/// The folder of fixture `name` (`stack/<name>` or `link/<name>`), which the flipbook family
/// keeps.
pub fn fixture_dir(name: &str) -> std::path::PathBuf {
    bedrock_addon_test_support::fixture::of("families/flipbooks").join(name)
}

/// The packs of fixture `name`, the highest first: `packs/0` is the lowest pack.
pub fn packs(name: &str) -> Vec<Pack> {
    let dir = fixture_dir(name).join("packs");
    let mut dirs: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .collect();
    dirs.sort();
    dirs.reverse();
    let count = dirs.len();
    dirs.iter()
        .enumerate()
        .map(|(top, dir)| pack_in(dir, (count - top) as u128, PackOrigin::User))
        .collect()
}

/// The stack of fixture `name`, its packs as `packs` gives them.
pub fn stack(name: &str) -> PackStack<Resource> {
    stack_of(packs(name))
}

/// The merged entries of `stack`.
pub fn entries(stack: &PackStack<Resource>) -> &[Flipbook] {
    &stack.flipbooks().entries
}

/// Every finding of the flipbooks of `stack`.
pub fn findings(stack: &PackStack<Resource>) -> Vec<Rendered> {
    rendered(stack.flipbooks().diagnostics())
}

/// The tiles of the merged entries, in order.
pub fn tiles(stack: &PackStack<Resource>) -> Vec<&str> {
    entries(stack).iter().map(Flipbook::atlas_tile).collect()
}

/// The information a member or root of the wrong type gives at `at`.
pub fn invalid(at: &str) -> Rendered {
    finding("core/invalid_value", Info, at, "invalid value")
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
    pack_with(n, "resources", &[], files, origin)
}

/// A pack of `files` with UUID `n`, one module of `module` type and the subpack folders
/// `subpacks`, opened as coming from `origin`.
pub fn pack_with(
    n: u128,
    module: &str,
    subpacks: &[&str],
    files: &[(&str, &[u8])],
    origin: PackOrigin,
) -> Pack {
    // A fixture that is about its manifest (a capability) ships its own.
    let mut all = Vec::new();
    if !files.iter().any(|(path, _)| *path == "manifest.json") {
        let manifest = manifest(n, module, subpacks);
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

/// The pack in the directory `dir`, with UUID `n`.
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
