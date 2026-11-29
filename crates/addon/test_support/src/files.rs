//! Folders on disk as a test reads them: the files below one, and the pack folders directly in
//! one.

use std::path::{Path, PathBuf};

/// Every file below `dir`, as `(path relative to dir with `/` separators, bytes)`, sorted.
pub fn files_below(dir: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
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
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// The folders directly below `dir`, sorted; none when `dir` cannot be read.
pub fn pack_roots(dir: &Path) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = std::fs::read_dir(dir).map_or_else(
        |_| Vec::new(),
        |entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect(),
    );
    roots.retain(|path| path.is_dir());
    roots.sort();
    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_below_lists_nested_files_sorted_with_slashes() {
        let dir = std::env::temp_dir().join(format!("test_support_files_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("b/c")).unwrap();
        std::fs::write(dir.join("b/c/z.txt"), b"z").unwrap();
        std::fs::write(dir.join("a.txt"), b"a").unwrap();
        let found = files_below(&dir);
        let roots = pack_roots(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            found,
            [
                ("a.txt".to_owned(), b"a".to_vec()),
                ("b/c/z.txt".to_owned(), b"z".to_vec())
            ]
        );
        assert_eq!(roots.len(), 1, "only the folder `b` is a pack root");
    }

    #[test]
    fn pack_roots_of_a_missing_folder_is_empty() {
        assert!(pack_roots(Path::new("/nonexistent/for/test_support")).is_empty());
    }
}
