//! Where the legacy documents of a family come from: the small JSON files of its fixtures.

use std::path::{Path, PathBuf};

use crate::writable::places::parse;

use super::probe::{Family, format_version, plain};

/// This package's folder, `crates/addon/addon`.
fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Where a legacy document is from: its version, its origin, the texts it may be a document
/// as (the first a reader loads and writes is taken), and the one member below the payload
/// that is probed (`None`: every place).
pub(super) struct Source {
    pub(super) version: String,
    pub(super) from: String,
    pub(super) texts: Vec<String>,
    pub(super) only: Option<Vec<String>>,
}

/// Every file below `at` with one of `extensions`, sorted.
fn files_below(at: &Path, extensions: &[&str], out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(at)
        .map_or_default(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect());
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files_below(&path, extensions, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| extensions.contains(&ext))
        {
            out.push(path);
        }
    }
}

/// The documents of the family's fixtures, for each of its folders `<name>`: every `.json` file
/// under 8 KiB of the family crate's fixtures (`families/<name>/tests/fixtures/`), and of
/// `tests/fixtures/<name>/` here.
pub(super) fn test_documents(family: &Family, out: &mut Vec<Source>) {
    // `crates/addon`, which the origin of a document is named relative to.
    let addon = manifest_dir()
        .parent()
        .map_or_else(manifest_dir, Path::to_path_buf);
    for folder in family.folders {
        let mut fixtures = Vec::new();
        files_below(
            &bedrock_addon_test_support::fixture::of(&format!("families/{folder}")),
            &["json"],
            &mut fixtures,
        );
        files_below(
            &bedrock_addon_test_support::fixture::root(manifest_dir()).join(folder),
            &["json"],
            &mut fixtures,
        );
        for fixture in fixtures {
            fixture_document(&addon, &fixture, out);
        }
    }
}

/// The JSON file at `fixture` as a document, when it is under 8 KiB.
fn fixture_document(addon: &Path, fixture: &Path, out: &mut Vec<Source>) {
    let Ok(bytes) = std::fs::read(fixture) else {
        return;
    };
    if bytes.len() > 8 << 10 {
        return;
    }
    let Ok(text) = String::from_utf8(bytes) else {
        return;
    };
    let Some(value) = parse(text.trim_start_matches('\u{feff}')) else {
        return;
    };
    let version = format_version(&value).unwrap_or_else(|| "none".to_owned());
    let Some(text) = plain(&value) else { return };
    out.push(Source {
        version,
        from: fixture
            .strip_prefix(addon)
            .unwrap_or(fixture)
            .display()
            .to_string(),
        texts: vec![text],
        only: None,
    });
}
