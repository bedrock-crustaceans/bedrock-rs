//! The `ui_defs` lists of several packs: united, each listed file taken from the packs that
//! have it.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::json_ui::ROOT_NAMESPACE;

use crate::json_ui::common::*;

#[test]
fn the_lists_of_the_packs_are_united_and_sorted() {
    // whatever order the packs list them in
    let stack = check("lists_united");
    let ui = stack.ui();
    let paths: Vec<&str> = ui.files.keys().map(String::as_str).collect();
    assert_eq!(paths, ["ui/a.json", "ui/b.json", "ui/c.json"]);
}

/// A listed file is the highest pack's that has it.
#[test]
fn a_listed_file_is_the_highest_pack_s_that_has_it() {
    let (stack, _) = case_stack("lists_united");
    let ui = stack.ui();
    assert_eq!(
        ui.origin(&"ui/c.json".to_owned()).unwrap().pack.index(),
        Some(0)
    );
    assert_eq!(
        ui.origin(&"ui/a.json".to_owned()).unwrap().pack.index(),
        Some(1)
    );
    assert_eq!(ui.origin(&"ui/zz.json".to_owned()), None);
}

#[test]
fn the_layers_of_the_lists_and_files_are_top_first() {
    let (stack, _) = case_stack("lists_united");
    let ui = stack.ui();
    let layers: Vec<(Option<usize>, &str)> = ui
        .layers()
        .iter()
        .map(|layer| (layer.origin.pack.index(), layer.origin.path.as_str()))
        .collect();
    assert_eq!(layers.len(), 5);
    assert!(layers[..2].iter().all(|(pack, _)| *pack == Some(0)));
    assert!(layers[2..].iter().all(|(pack, _)| *pack == Some(1)));
    assert!(layers.contains(&(Some(0), "ui/_ui_defs.json")));
    assert!(ui.layers()[0].json.is_object());
}

#[test]
fn a_list_that_is_no_json_is_reported_and_lists_nothing() {
    let stack = check("list_that_is_no_json");
    let text = &texts(&stack, "json_ui/parse_error")[0];
    assert!(
        text.starts_with("JSON Parse error in file: ui/_ui_defs.json\n\n") && text.ends_with('\n'),
        "{text:?}"
    );
    // the broken list's own file is not loaded: only the other pack's list counts
    assert!(!stack.ui().files.contains_key("ui/b.json"));
}

/// A finding about a listed file is at the element of the list that names it: of several
/// lists the highest pack's, of several elements the last.
#[test]
fn a_finding_about_a_listed_file_is_at_its_element_of_the_list() {
    let stack = stack_of(&[
        &[
            (
                "ui/_ui_defs.json",
                r#"{ "ui_defs": ["ui/zz.json", "ui/a.json", "hud/b.json"] }"#,
            ),
            ("ui/a.json", "{}"),
        ],
        &[(
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["ui/a.json", "ui/yy.json", "ui/c.txt", "ui/yy.json", 5] }"#,
        )],
    ]);
    let mut at: Vec<(&str, Option<usize>, String, String)> = stack
        .ui()
        .diagnostics()
        .filter(|d| matches!(d.code.id(), "json_ui/not_loaded" | "core/file_not_loaded"))
        .map(|d| {
            assert_eq!(d.severity, Severity::Info);
            assert_eq!(
                d.location.path.as_ref().unwrap().as_str(),
                "ui/_ui_defs.json"
            );
            (
                d.code.id(),
                d.location.pack.as_ref().unwrap().index(),
                d.location.json_path.to_string(),
                d.code.to_string(),
            )
        })
        .collect();
    at.sort();
    let not_loaded = |path: &str| {
        format!(
            "The following file could not be loaded: {path}. Make sure the file exists or remove the reference in '_ui_defs.json'"
        )
    };
    let unread = "file indexed but not loaded".to_owned();
    let row = |code: &'static str, pack: usize, at: &str, text: String| {
        (code, Some(pack), at.to_owned(), text)
    };
    assert_eq!(
        at,
        [
            row("core/file_not_loaded", 0, "ui_defs/2", unread.clone()),
            row("core/file_not_loaded", 1, "ui_defs/2", unread),
            row(
                "json_ui/not_loaded",
                0,
                "ui_defs/3",
                not_loaded("ui/yy.json")
            ),
            // the non-string element reads as the empty path (d05)
            row("json_ui/not_loaded", 0, "ui_defs/4", not_loaded("")),
            row(
                "json_ui/not_loaded",
                1,
                "ui_defs/0",
                not_loaded("ui/zz.json")
            ),
        ]
    );
    // the index is an index segment, not a member named "3"
    let finding = stack
        .ui()
        .diagnostics()
        .find(|d| d.location.json_path.to_string() == "ui_defs/3")
        .unwrap();
    let mut expected = bedrock_addon::json::JsonPath::new();
    expected.push("ui_defs");
    expected.push_index(3);
    assert_eq!(finding.location.json_path, expected);
}

/// The lists of two packs that name themselves and the global variables find both in each
/// pack: one layer per file of each pack, the top pack's copy first.
#[test]
fn lists_that_name_themselves_or_the_global_variables_find_both_in_every_pack() {
    let files: &[(&str, &str)] = &[
        (
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["ui/_ui_defs.json", "ui/_global_variables.json", "ui/a.json"] }"#,
        ),
        ("ui/_global_variables.json", r#"{ "$x": 1 }"#),
        ("ui/a.json", r#"{ "j": { "type": "panel" } }"#),
    ];
    let stack = stack_of(&[files, files]);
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
    assert_eq!(ui.layers().len(), 3 * 2);
    assert_eq!(
        ui.origin(&"ui/_global_variables.json".to_owned())
            .unwrap()
            .pack
            .index(),
        Some(0)
    );
}
