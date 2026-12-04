//! The package-include rail of `bedrock_addon`: which of its test files include a file
//! outside the package (`bedrock_addon_test_support::package` says what is seen and why it
//! matters).

use bedrock_addon_test_support::package::{includes_outside_the_package, rust_files};

/// The test files of this package that include a file outside it, and are known to, as
/// `"<file>: <path>"`. None: no test file of this package includes one of another package; a
/// helper the tests share with a family crate is copied into `tests/it/<family>/common.rs`.
const KNOWN_OUTSIDE: &[&str] = &[];

/// This package builds from its own files: no test file includes one of another crate but the
/// ones [`KNOWN_OUTSIDE`] lists.
#[test]
fn no_test_file_of_this_package_includes_a_file_outside_it() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(root, &root.join("tests"), &mut files);
    let mut found: Vec<String> = files
        .iter()
        .flat_map(|(file, text)| includes_outside_the_package(file, text))
        .collect();
    found.sort();
    let mut known: Vec<&str> = KNOWN_OUTSIDE.to_vec();
    known.sort_unstable();
    assert_eq!(
        found,
        known,
        "includes that leave {}",
        env!("CARGO_PKG_NAME")
    );
    // The file this test is in is one of the package's.
    assert!(
        files
            .iter()
            .any(|(file, _)| file == "tests/it/package_includes.rs"),
        "the walk finds this file"
    );
}
