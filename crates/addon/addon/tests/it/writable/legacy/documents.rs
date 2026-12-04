//! Where the legacy documents of a family come from: the JSON literals of its tests and the
//! small JSON files of its fixtures.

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

/// The raw string literals of a Rust source that begin as a JSON object or array.
fn literals(source: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find("r#") {
        let after = &rest[at + 1..];
        let hashes = after.bytes().take_while(|byte| *byte == b'#').count();
        let body = &after[hashes..];
        let Some(body) = body.strip_prefix('"') else {
            rest = &rest[at + 2..];
            continue;
        };
        let close = format!("\"{}", "#".repeat(hashes));
        let Some(end) = body.find(&close) else {
            break;
        };
        let literal = &body[..end];
        if literal.trim_start().starts_with(['{', '[']) {
            out.push(literal);
        }
        rest = &body[end + close.len()..];
    }
    out
}

/// The documents of the family's tests and fixtures, for each of its folders `<name>`:
///
/// * every JSON literal of the tests of the family crate (`families/<name>/tests/`) and of the
///   stack tests here (`tests/it/<name>.rs` and `tests/it/<name>/`);
/// * every JSON literal of the link tests of the rules that start at the family
///   (`tests/it/link/**/<name>.rs` and `<name>_*.rs`, by the family's name or a folder's);
/// * every `.json` file under 8 KiB of the family crate's fixtures
///   (`families/<name>/tests/fixtures/`), and of `tests/fixtures/<name>/` here.
pub(super) fn test_documents(family: &Family, out: &mut Vec<Source>) {
    // `crates/addon`, which the origin of a document is named relative to.
    let addon = manifest_dir()
        .parent()
        .map_or_else(manifest_dir, Path::to_path_buf);
    let tests = manifest_dir().join("tests");
    // The test target, one module per family or concern.
    let it = tests.join("it");
    let families = addon.join("families");
    // The link tests of the rules that start at the family, named for the family or for one
    // of its folders: `link/<area>/<name>.rs` and `link/<area>/<name>_<other family>.rs`.
    let mut links = Vec::new();
    files_below(&it.join("link"), &["rs"], &mut links);
    let names: Vec<&str> = std::iter::once(family.name)
        .chain(family.folders.iter().copied())
        .collect();
    for link in links {
        let starts_at_the_family =
            link.file_stem()
                .and_then(|stem| stem.to_str())
                .is_some_and(|stem| {
                    names.iter().any(|name| {
                        stem == *name
                            || stem
                                .strip_prefix(name)
                                .is_some_and(|rest| rest.starts_with('_'))
                    })
                });
        if starts_at_the_family {
            literal_documents(&addon, &link, out);
        }
    }
    for folder in family.folders {
        let own = families.join(folder).join("tests");
        let mut sources = Vec::new();
        files_below(&own, &["rs"], &mut sources);
        sources.push(it.join(format!("{folder}.rs")));
        files_below(&it.join(folder), &["rs"], &mut sources);
        for source in sources {
            literal_documents(&addon, &source, out);
        }
        let mut fixtures = Vec::new();
        files_below(&own.join("fixtures"), &["json"], &mut fixtures);
        files_below(
            &tests.join("fixtures").join(folder),
            &["json"],
            &mut fixtures,
        );
        for fixture in fixtures {
            fixture_document(&addon, &fixture, out);
        }
    }
}

/// The JSON literals of the Rust source at `source`, each a document.
fn literal_documents(addon: &Path, source: &Path, out: &mut Vec<Source>) {
    let Ok(text) = std::fs::read_to_string(source) else {
        return;
    };
    let name = source.strip_prefix(addon).unwrap_or(source).display();
    for (number, literal) in literals(&text).into_iter().enumerate() {
        let Some(value) = parse(literal) else {
            continue;
        };
        let version = format_version(&value).unwrap_or_else(|| "none".to_owned());
        let Some(text) = plain(&value) else { continue };
        out.push(Source {
            version,
            from: format!("{name} literal {number}"),
            texts: vec![text],
            only: None,
        });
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

#[cfg(test)]
mod tests {
    use super::literals;

    #[test]
    fn the_json_literals_of_a_source_are_found() {
        let source = "let a = r#\"{\"a\": 1}\"#; let b = r##\"[\"#\"]\"##; let c = r#\"text\"#;";
        assert_eq!(literals(source), [r#"{"a": 1}"#, r##"["#"]"##]);
    }
}
