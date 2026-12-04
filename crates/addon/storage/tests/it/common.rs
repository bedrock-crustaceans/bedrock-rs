//! The fixtures of this package (`tests/fixtures/`) and the game's files
//! (`BEDROCK_ADDON_CORPUS`).

use std::path::PathBuf;

/// `tests/fixtures/<relative>`.
pub fn fixture_path(relative: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// The bytes of `tests/fixtures/<relative>`.
pub fn fixture(relative: &str) -> Vec<u8> {
    let path = fixture_path(relative);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The file names in `tests/fixtures/<relative>`, sorted.
pub fn fixture_names(relative: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(fixture_path(relative))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Every file whose name ends in `suffix` below `$BEDROCK_ADDON_CORPUS/<top>` for each of
/// `tops`, sorted; `None` (with the `SKIPPED (not a pass)` line) when the variable is unset or
/// a directory is missing, so the test is skipped.
pub fn game_files(tops: &[&str], suffix: &str) -> Option<Vec<PathBuf>> {
    use bedrock_addon_test_support::corpus::{CORPUS, not_set, skipped};

    let Some(root) = std::env::var_os(CORPUS) else {
        skipped("the game's files", not_set(CORPUS));
        return None;
    };
    let mut files = Vec::new();
    for top in tops {
        let dir = PathBuf::from(&root).join(top);
        if !dir.is_dir() {
            skipped("the game's files", format!("{} is missing", dir.display()));
            return None;
        }
        let mut stack = vec![dir];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(suffix))
                {
                    files.push(path);
                }
            }
        }
    }
    files.sort();
    Some(files)
}
