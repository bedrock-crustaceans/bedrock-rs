//! The fixture folder a package's tests read, found from the caller's own
//! `env!("CARGO_MANIFEST_DIR")`.

use std::path::{Path, PathBuf};

/// The `tests/fixtures` folder of the package at `manifest_dir`: a test passes its
/// `env!("CARGO_MANIFEST_DIR")` and reads its own package's fixtures. A document another
/// package owns is read with [`of`].
pub fn root(manifest_dir: impl AsRef<Path>) -> PathBuf {
    manifest_dir.as_ref().join("tests/fixtures")
}

/// The `tests/fixtures` folder of the add-on package in `crate_dir`, a folder under
/// `crates/addon` (`"families/fog"`, `"manifest"`, `"addon"`), whichever package asks: a test
/// of one package reads a document another package owns where that package keeps it, with no
/// second copy.
pub fn of(crate_dir: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(crate_dir)
        .join("tests/fixtures")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fixtures_of_a_named_package_are_that_package_s() {
        assert_eq!(
            folder(&of("core")),
            folder(&sibling("core/tests/fixtures")),
            "core's folder, asked for by name"
        );
        assert!(folder(&of("core")).is_some(), "core has a tests/fixtures");
    }

    /// A crate folder beside this one, `crates/addon/<name>`.
    fn sibling(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(name)
    }

    /// The folder `path` names, with `..` resolved; `None` when there is none.
    fn folder(path: &Path) -> Option<PathBuf> {
        std::fs::canonicalize(path).ok().filter(|p| p.is_dir())
    }

    #[test]
    fn a_package_with_its_own_fixtures_reads_its_own() {
        assert_eq!(
            folder(&root(sibling("core"))),
            folder(&sibling("core/tests/fixtures"))
        );
        assert_eq!(
            folder(&root(sibling("addon"))),
            folder(&sibling("addon/tests/fixtures")),
        );
        assert!(folder(&root(sibling("core"))).is_some());
    }

    /// No package reads another's folder through `root`: a package without `tests/fixtures`
    /// is given its own path, which does not exist, and not `bedrock_addon`'s.
    #[test]
    fn a_package_without_fixtures_is_not_given_another_package_s() {
        let family = sibling("families/no_such_family");
        assert_eq!(root(&family), family.join("tests/fixtures"));
    }
}
