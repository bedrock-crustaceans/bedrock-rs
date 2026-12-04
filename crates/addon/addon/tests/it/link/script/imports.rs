//! What the main file of a script module imports: the files of its bundle and the modules its
//! plugin got.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::StackSet;

use super::common::{MAIN, SERVER, loaded, script_pack, told, world};

/// A script pack that depends on `@minecraft/server` and whose main file is `main`.
fn importing(main: &str) -> StackSet {
    super::common::main_world(SERVER, main)
}

/// A static import of a file the bundle does not have.
const STATIC_IMPORT: &str = "import \"./gone.js\";\n";
/// A literal `import()` of a file the bundle does not have.
const DYNAMIC_IMPORT: &str = "import(\"./late.js\");\n";
/// An import of the bundle's folder itself.
const FOLDER_IMPORT: &str = "import \"./\";\n";
/// A static import of a module the plugin did not ask for.
const STATIC_MODULE: &str = "import \"@minecraft/server\";\nimport \"@minecraft/server-ui\";\n";
/// An `import()` of a module the plugin did not ask for.
const DYNAMIC_MODULE: &str = "import(\"@minecraft/server-admin\");\n";
/// An import of a module no add-on may use.
const RESTRICTED_MODULE: &str = "import \"@minecraft/server-bindings\";\n";

/// A bundle whose main file imports `./lib` and `./Lib`, and has `lib.js` alone.
fn importing_in_two_cases() -> StackSet {
    world(vec![script_pack(
        1,
        MAIN,
        SERVER,
        &[
            ("scripts/main.js", "import \"./lib\";\nimport \"./Lib\";\n"),
            ("scripts/lib.js", ""),
        ],
    )])
}

/// Every world here, for the tests of what every script rule shares.
pub fn worlds() -> Vec<StackSet> {
    let mut worlds: Vec<StackSet> = [
        STATIC_IMPORT,
        DYNAMIC_IMPORT,
        FOLDER_IMPORT,
        STATIC_MODULE,
        DYNAMIC_MODULE,
        RESTRICTED_MODULE,
    ]
    .into_iter()
    .map(importing)
    .collect();
    worlds.push(importing_in_two_cases());
    worlds
}

/// A static import that finds nothing fails the plugin.
#[test]
fn a_static_import_of_a_file_the_bundle_does_not_have_is_an_error() {
    assert_eq!(
        loaded(&importing(STATIC_IMPORT)),
        [told(
            "core/script_import_not_found",
            Severity::Error,
            "scripts/main.js",
            ""
        )]
    );
}

/// A literal `import()` that finds nothing rejects one promise.
#[test]
fn a_dynamic_import_of_a_file_the_bundle_does_not_have_is_an_information() {
    assert_eq!(
        loaded(&importing(DYNAMIC_IMPORT)),
        [told(
            "core/script_import_not_found",
            Severity::Info,
            "scripts/main.js",
            ""
        )]
    );
}

/// The game's normaliser throws on the folder itself, and the server terminates.
#[test]
fn an_import_of_the_bundle_s_folder_crashes_the_engine() {
    assert_eq!(
        loaded(&importing(FOLDER_IMPORT)),
        [told(
            "core/script_import_crashes_engine",
            Severity::Error,
            "scripts/main.js",
            ""
        )]
    );
}

/// `.js` is appended and names are case-sensitive: `./Lib` is `Lib.js`, not `lib.js`.
#[test]
fn an_import_is_matched_with_js_appended_and_its_case() {
    assert_eq!(
        loaded(&importing_in_two_cases()),
        [told(
            "core/script_import_not_found",
            Severity::Error,
            "scripts/main.js",
            ""
        )]
    );
}

#[test]
fn a_static_import_of_a_module_the_plugin_did_not_get_is_an_error() {
    assert_eq!(
        loaded(&importing(STATIC_MODULE)),
        [told(
            "core/script_module_unrecognized",
            Severity::Error,
            "scripts/main.js",
            ""
        )]
    );
}

#[test]
fn a_dynamic_import_of_a_module_the_plugin_did_not_get_is_an_information() {
    assert_eq!(
        loaded(&importing(DYNAMIC_MODULE)),
        [told(
            "core/script_module_unrecognized",
            Severity::Info,
            "scripts/main.js",
            ""
        )]
    );
}

#[test]
fn an_import_of_a_restricted_module_is_an_error() {
    assert_eq!(
        loaded(&importing(RESTRICTED_MODULE)),
        [told(
            "core/script_module_restricted",
            Severity::Error,
            "scripts/main.js",
            ""
        )]
    );
}
