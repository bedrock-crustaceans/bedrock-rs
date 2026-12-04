//! Helpers of the stack tests of `texts/*.lang` and `texts/languages.json`: the fixtures of the
//! lang family, and packs and stacks built from them or from inline text.

use std::path::PathBuf;

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::lang::Language;
use bedrock_addon::pack::{Pack, PackStack, Side};

/// The fixture directory of the lang family.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/lang")
}

/// The bytes of fixture `name`.
pub fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixtures().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

pub fn lang_of(code: &str) -> Language {
    Language::new(code)
}

/// The resource stack of fixture case `stack/<case>`.
pub fn case(case: &str) -> PackStack<bedrock_addon::pack::Resource> {
    resource_stack(fixture_packs(&format!("stack/{case}"), "resources"))
}

/// A vanilla-like bottom pack listing `codes`, with these `.lang` files.
pub fn base_pack(codes: &str, langs: &[(&str, &str)]) -> Pack {
    let mut files = vec![("texts/languages.json", codes)];
    files.extend(langs.iter().copied());
    pack_with(1, "resources", &files)
}

/// The language codes `stack` lists, in order.
pub fn codes<S: Side>(stack: &PackStack<S>) -> Vec<String> {
    stack
        .languages()
        .codes
        .iter()
        .map(|code| code.as_str().to_owned())
        .collect()
}

/// The findings of `languages()` with `code`'s name at `severity`, as `(pack index, path,
/// breadcrumb)`.
pub fn language_findings<S: Side>(
    stack: &PackStack<S>,
    code: &str,
    severity: Severity,
) -> Vec<(Option<usize>, String, String)> {
    stack
        .languages()
        .diagnostics()
        .filter(|d| d.code.id() == code && d.severity == severity)
        .map(place)
        .collect()
}

/// Where a finding is: `(pack index, path, breadcrumb)`.
pub fn place(diagnostic: &Diagnostic) -> (Option<usize>, String, String) {
    (
        diagnostic
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        diagnostic
            .location
            .path
            .as_ref()
            .map_or_default(ToString::to_string),
        diagnostic.location.json_path.to_string(),
    )
}

/// Every file below fixture directory `dir`, as pack-relative paths, sorted.
pub fn files_below(dir: &str) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((relative, std::fs::read(&path).unwrap()));
            }
        }
    }
    let root = fixtures().join(dir);
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out.sort();
    out
}

/// A format-2 manifest of pack `n` with one module of `kind` (`resources` or `data`) and the
/// header `name`.
pub fn manifest(n: u128, kind: &str, name: &str) -> String {
    let uuid = uuid::Uuid::from_u128(n);
    let module = uuid::Uuid::from_u128(n ^ (0xabcd_u128 << 64));
    format!(
        r#"{{"format_version": 2, "header": {{"name": "{name}", "description": "", "uuid": "{uuid}", "version": [1, 0, 0], "min_engine_version": [1, 21, 0]}}, "modules": [{{"type": "{kind}", "uuid": "{module}", "version": [1, 0, 0]}}]}}"#
    )
}

/// Pack `n` of `kind` holding `files`; a `manifest.json` among them is the pack's, otherwise
/// one named `pack <n>` is added.
pub fn pack_of(n: u128, kind: &str, files: Vec<(String, Vec<u8>)>) -> bedrock_addon::pack::Pack {
    use bedrock_addon::pack::{OpenOptions, Pack};
    use bedrock_addon::storage::PackPath;
    let mut all: Vec<(PackPath, bytes::Bytes)> = Vec::new();
    if !files.iter().any(|(path, _)| path == "manifest.json") {
        all.push((
            PackPath::from_static("manifest.json"),
            bytes::Bytes::from(manifest(n, kind, &format!("pack {n}"))),
        ));
    }
    all.extend(
        files
            .into_iter()
            .map(|(path, bytes)| (PackPath::new(&path).unwrap(), bytes::Bytes::from(bytes))),
    );
    Pack::from_files(all, &OpenOptions::default()).expect("the pack opens")
}

/// Pack `n` of `kind` with these text files.
pub fn pack_with(n: u128, kind: &str, files: &[(&str, &str)]) -> bedrock_addon::pack::Pack {
    pack_of(
        n,
        kind,
        files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
            .collect(),
    )
}

/// The packs of fixture case `case` (one subfolder per pack, bottom first on disk), top first
/// as a stack takes them.
pub fn fixture_packs(case: &str, kind: &str) -> Vec<bedrock_addon::pack::Pack> {
    let mut folders: Vec<String> = std::fs::read_dir(fixtures().join(case))
        .unwrap_or_else(|e| panic!("{case}: {e}"))
        .filter_map(|entry| entry.unwrap().file_name().into_string().ok())
        .collect();
    folders.sort();
    let mut packs: Vec<_> = folders
        .iter()
        .enumerate()
        .map(|(index, folder)| {
            pack_of(
                index as u128 + 1,
                kind,
                files_below(&format!("{case}/{folder}")),
            )
        })
        .collect();
    packs.reverse();
    packs
}

/// A resource stack of `packs`, top first.
pub fn resource_stack(
    packs: Vec<bedrock_addon::pack::Pack>,
) -> bedrock_addon::pack::PackStack<bedrock_addon::pack::Resource> {
    bedrock_addon::pack::PackStack::of(packs, bedrock_addon::load::LoadOptions::default())
        .expect("resource packs")
}

/// A behaviour stack of `packs`, top first.
pub fn behavior_stack(
    packs: Vec<bedrock_addon::pack::Pack>,
) -> bedrock_addon::pack::PackStack<bedrock_addon::pack::Behavior> {
    bedrock_addon::pack::PackStack::of(packs, bedrock_addon::load::LoadOptions::default())
        .expect("behaviour packs")
}
