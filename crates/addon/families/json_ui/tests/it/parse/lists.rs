//! One pack's `ui/_ui_defs.json`: which files it loads, and what it reports about the ones it does not.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_json_ui::ROOT_NAMESPACE;

use crate::common::*;

#[test]
fn the_determinism_fragment_loads_clean() {
    let dir = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("determinism/resource_pack");
    let read = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap();
    let stack = pack_with(&[
        ("ui/_ui_defs.json", &read("ui/_ui_defs.json")),
        (
            "ui/_global_variables.json",
            &read("ui/_global_variables.json"),
        ),
        (
            "ui/determinism_screen.json",
            &read("ui/determinism_screen.json"),
        ),
    ]);
    assert!(findings(&stack).is_empty(), "{:?}", findings(&stack));
    assert!(
        stack
            .ui()
            .get("determinism", "determinism_screen")
            .is_some()
    );
}

#[test]
fn a_listed_file_the_pack_lacks_is_reported_at_its_list() {
    let stack = check("listed_file_missing");
    let missing = stack
        .ui()
        .diagnostics()
        .find(|d| d.code.id() == "json_ui/not_loaded")
        .unwrap();
    // reported against the pack that lists the file, at its list
    assert_eq!(missing.location.pack.as_ref().unwrap().index(), Some(0));
    assert_eq!(
        missing.location.path.as_ref().unwrap().as_str(),
        "ui/_ui_defs.json"
    );
}

#[test]
fn a_file_no_list_names_is_not_read() {
    let stack = check("unlisted_file");
    assert!(stack.ui().get("x", "one").is_none());
    assert!(
        stack
            .ui()
            .layers()
            .iter()
            .all(|layer| layer.origin.path.as_str() != "ui/x.json")
    );
}

#[test]
fn a_list_element_that_is_no_string_is_the_empty_path() {
    check("list_element_not_a_string");
}

#[test]
fn comments_in_the_files_are_read_through() {
    check("comments");
}

/// The game stops on a debug assertion ("Didn't find any files!"); we report an
/// information.
#[test]
fn an_empty_list_is_an_info() {
    for files in [
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": [] }"#),
            ("ui/a.json", "{}"),
        ][..],
        &[("ui/a.json", "{}")][..],
        &[("ui/_ui_defs.json", r#"{ "other": ["ui/a.json"] }"#)][..],
    ] {
        let stack = pack_with(files);
        assert_eq!(
            findings(&stack),
            vec![(
                "core/no_ui_definitions",
                Severity::Info,
                "no UI definition files".to_owned()
            )]
        );
        assert!(stack.ui().files.is_empty());
    }
}

/// A pack without any file below `ui/` has no UI to report on.
#[test]
fn a_pack_without_a_ui_file_has_no_finding() {
    let stack = pack_with(&[("texts/en_US.lang", "a=b\n")]);
    assert!(findings(&stack).is_empty());
    assert!(stack.ui().layers().is_empty());
}

/// One listed path is enough for no information, even when the file is missing.
#[test]
fn one_listed_path_is_a_list_that_is_not_empty() {
    let stack = pack_with(&[("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#)]);
    assert!(texts(&stack, "core/no_ui_definitions").is_empty());
}

/// The game reads any pack-relative path a list names; we read only the files below `ui/`.
#[test]
fn a_listed_path_outside_ui_is_not_read() {
    let stack = pack_with(&[
        (
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["hud/a.json", "ui/a.json"] }"#,
        ),
        ("hud/a.json", r#"{ "k": { "type": "panel" } }"#),
        ("ui/a.json", r#"{ "j": { "type": "panel" } }"#),
    ]);
    assert_eq!(
        findings(&stack),
        vec![(
            "core/file_not_loaded",
            Severity::Info,
            "file indexed but not loaded".to_owned()
        )]
    );
    assert!(stack.ui().get(ROOT_NAMESPACE, "k").is_none());
    assert!(stack.ui().get(ROOT_NAMESPACE, "j").is_some());
}

/// The game reads whatever path a list names; we ask only for the `.json` files below `ui/`,
/// so that no picture or archive an author left there is read.
#[test]
fn a_listed_file_that_is_no_json_file_is_not_read() {
    let stack = pack_with(&[
        (
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["ui/a.txt", "ui/b.JSON", "ui/gone.txt"] }"#,
        ),
        ("ui/a.txt", r#"{ "k": { "type": "panel" } }"#),
        ("ui/b.JSON", r#"{ "j": { "type": "panel" } }"#),
    ]);
    let found: Vec<&str> = findings(&stack).iter().map(|(name, _, _)| *name).collect();
    assert_eq!(found, ["core/file_not_loaded", "core/file_not_loaded"]);
    assert!(stack.ui().get(ROOT_NAMESPACE, "k").is_none());
    assert!(stack.ui().get(ROOT_NAMESPACE, "j").is_some());
}

/// The game's reader may leave a partial result behind; we load nothing of the file.
#[test]
fn a_file_that_is_no_json_loads_nothing_of_it() {
    let stack = pack_with(&[
        ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
        ("ui/a.json", r#"{ "first": { "type": "panel" }, "second": "#),
    ]);
    assert!(stack.ui().files.is_empty());
    assert_eq!(stack.ui().controls().count(), 0);
}

/// A list may name the list itself and the global variables: both files exist, so neither is
/// "could not be loaded". The game loads every listed path as a UI file; these two are that
/// besides what they always are, and each has one layer.
#[test]
fn a_list_that_names_itself_or_the_global_variables_finds_both() {
    let stack = pack_with(&[
        (
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["ui/_ui_defs.json", "ui/_global_variables.json", "ui/a.json"] }"#,
        ),
        ("ui/_global_variables.json", r#"{ "$x": 1 }"#),
        ("ui/a.json", r#"{ "j": { "type": "panel" } }"#),
    ]);
    assert_eq!(texts(&stack, "json_ui/not_loaded"), Vec::<String>::new());
    assert_eq!(texts(&stack, "core/file_not_loaded"), Vec::<String>::new());
    let ui = stack.ui();
    // what they always are
    assert!(ui.get(ROOT_NAMESPACE, "j").is_some());
    assert!(ui.global_variables.get("$x").is_some());
    // and listed files like any other
    let paths: Vec<&str> = ui.files.keys().map(String::as_str).collect();
    assert_eq!(
        paths,
        ["ui/_global_variables.json", "ui/_ui_defs.json", "ui/a.json"]
    );
    assert_eq!(ui.layers().len(), 3);
    assert_eq!(
        ui.origin(&"ui/_global_variables.json".to_owned())
            .unwrap()
            .pack
            .index(),
        Some(0)
    );
}

#[test]
fn a_list_that_names_global_variables_no_pack_has_is_missing_them() {
    let stack = pack_with(&[(
        "ui/_ui_defs.json",
        r#"{ "ui_defs": ["ui/_global_variables.json"] }"#,
    )]);
    assert_eq!(texts(&stack, "json_ui/not_loaded").len(), 1);
}

/// Past the reader's limit of 128 levels a copy is no JSON: the file contributes nothing. Three
/// JSON levels per child (`controls`, the element, its body): 60 children are 182 levels.
#[test]
fn a_file_nested_past_the_json_depth_limit_is_no_json() {
    let mut body = r#"{ "type": "panel" }"#.to_owned();
    for _ in 0..60 {
        body = format!(r#"{{ "type": "panel", "controls": [ {{ "c": {body} }} ] }}"#);
    }
    let stack = one_file(&format!(r#"{{ "root": {body} }}"#));
    assert_eq!(texts(&stack, "json_ui/parse_error").len(), 1);
    assert!(stack.ui().files.is_empty());
}
