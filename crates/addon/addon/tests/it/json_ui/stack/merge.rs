//! The copies of one file merged from the lowest pack up: overrides by short name and by path,
//! the copies rolled back, the pack reports, and the depth of the merged file.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::json_ui::{ROOT_NAMESPACE, UiPackErrorKind};

use crate::json_ui::common::*;

#[test]
fn an_override_by_short_name_keeps_the_base_key() {
    let stack = check("override_by_short_name");
    let ui = stack.ui();
    // the key keeps its `@a.base`
    assert!(
        ui.files["ui/a.json"]
            .defs
            .keys()
            .any(|key| key.to_string() == "root@a.base")
    );
}

#[test]
fn a_merged_file_is_the_top_pack_s_with_the_lower_packs_as_contributors() {
    let (stack, _) = case_stack("override_by_short_name");
    let ui = stack.ui();
    let origin = ui.origin(&"ui/a.json".to_owned()).unwrap();
    assert_eq!(origin.pack.index(), Some(0));
    assert_eq!(origin.contributors.len(), 1);
    assert_eq!(origin.contributors[0].index(), Some(1));
}

#[test]
fn objects_merge_member_by_member() {
    check("objects_merged");
}

#[test]
fn an_overlay_array_replaces_the_base_array() {
    check("array_replaced");
}

#[test]
fn a_path_key_overrides_a_child() {
    check("override_by_path");
}

#[test]
fn a_path_key_that_names_no_control_is_reported() {
    let stack = check("path_to_no_control");
    let ui = stack.ui();
    assert_eq!(ui.reports.len(), 1);
    assert_eq!(ui.reports[0].pack.index(), Some(0));
    let error = &ui.reports[0].errors[0];
    assert_eq!(error.kind, UiPackErrorKind::MissingControl);
    assert_eq!(
        error.to_string(),
        "ui/a.json: Can't find the control: root/nope"
    );
}

#[test]
fn a_rolled_back_copy_is_no_part_of_the_merged_file() {
    let (stack, _) = case_stack("path_to_no_control");
    let ui = stack.ui();
    let origin = ui.origin(&"ui/a.json".to_owned()).unwrap();
    assert_eq!(origin.pack.index(), Some(1));
    assert!(origin.contributors.is_empty());
}

#[test]
fn a_path_key_that_misses_at_any_step_is_reported() {
    // the first segment is not a base short name; a node without `controls`; a missing
    // child deeper down
    for key in ["nope/x", "leaf/x", "root/x/deeper"] {
        let overlay = format!(r#"{{ "{key}": {{ "layer": 1 }} }}"#);
        let stack = stack_of(&[
            &[
                ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
                (
                    "ui/a.json",
                    r#"{ "namespace": "a", "root": { "type": "panel", "controls": [ { "x@a.leaf": {} } ] },
                        "leaf": { "type": "label", "text": "hi" } }"#,
                ),
            ],
            &[("ui/a.json", &overlay)],
        ]);
        assert_eq!(
            texts(&stack, "json_ui/pack_missing_control"),
            vec![format!("ui/a.json: Can't find the control: {key}")]
        );
    }
}

#[test]
fn an_overlay_adds_a_new_definition() {
    check("new_definition");
}

/// The game merges a member with the same name and another base in as a second member,
/// silently; we report it as a rebased override and a duplicate.
#[test]
fn an_override_with_another_base_is_reported() {
    check("rebased_override");
}

/// An overlay member with the same key as the base's is no rebase.
#[test]
fn an_override_with_the_base_s_own_key_is_no_rebase() {
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            (
                "ui/a.json",
                r#"{ "base": {}, "root@base": { "type": "panel" } }"#,
            ),
        ],
        &[(
            "ui/a.json",
            r#"{ "root@base": { "layer": 2 }, "new@base": { "type": "panel" } }"#,
        )],
    ]);
    assert!(findings(&stack).is_empty(), "{:?}", findings(&stack));
}

#[test]
fn a_copy_with_an_error_is_rolled_back_whole() {
    check("copy_rolled_back");
}

#[test]
fn three_copies_merge_from_the_lowest_pack_up() {
    check("three_packs");
}

#[test]
fn an_error_in_the_top_copy_rolls_back_that_copy_only() {
    check("three_packs_error_on_top");
}

#[test]
fn an_overlay_copy_that_is_no_json_is_reported() {
    let stack = check("overlay_that_is_no_json");
    let text = &texts(&stack, "json_ui/pack_parse_error")[0];
    assert!(
        text.starts_with("ui/a.json: Unable to parse UI JSON file with stack: "),
        "{text:?}"
    );
}

#[test]
fn a_base_copy_that_is_no_json_is_reported() {
    let stack = check("base_that_is_no_json");
    let text = &texts(&stack, "json_ui/parse_error")[0];
    assert!(
        text.starts_with("JSON Parse error in file: ui/a.json\n\n"),
        "{text:?}"
    );
}

#[test]
fn a_base_copy_that_is_no_json_leaves_no_merged_file() {
    let (stack, _) = case_stack("base_that_is_no_json");
    assert_eq!(stack.ui().origin(&"ui/a.json".to_owned()), None);
}

#[test]
fn an_overlay_texture_with_its_uv_is_kept_beside_the_base_texture() {
    let stack = check("texture_with_uv");
    let img = control(&stack, "a", "img");
    assert_eq!(img.get("texture").unwrap().as_str().unwrap(), "t1");
    assert_eq!(img.texture(), Some("t2"));
}

#[test]
fn a_texture_with_uv_size_alone_is_paired_too() {
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            (
                "ui/a.json",
                r#"{ "img": { "type": "image", "texture": "t1", "uv_size": [8, 8] } }"#,
            ),
        ],
        &[(
            "ui/a.json",
            r#"{ "img": { "texture": "t2", "uv_size": [4, 4] } }"#,
        )],
        &[(
            "ui/a.json",
            r#"{ "img": { "texture": "t3", "uv": [1, 1] } }"#,
        )],
    ]);
    let img = control(&stack, ROOT_NAMESPACE, "img");
    assert!(img.get("texture:1").is_some() && img.get("texture:2").is_some());
    // the highest pack's texture is the one read
    assert_eq!(img.texture(), Some("t3"));
}

#[test]
fn an_overlay_texture_without_uv_replaces_the_base_texture() {
    let stack = check("texture_without_uv");
    assert_eq!(control(&stack, "a", "img").texture(), Some("t2"));
}

#[test]
fn a_null_overlay_member_is_skipped() {
    check("null_member");
}

#[test]
fn invalid_child_names_an_overlay_brings_are_a_warning() {
    let stack = check("overlay_with_invalid_child_names");
    let error = &stack.ui().reports[0].errors[0];
    assert_eq!(error.kind, UiPackErrorKind::InvalidChildNames);
    assert_eq!(error.severity, Severity::Warning);
}

#[test]
fn names_already_invalid_in_the_base_are_not_reported_for_the_overlay() {
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            (
                "ui/a.json",
                r#"{ "namespace": "a", "leaf": { "type": "label", "text": "t" },
                    "root": { "type": "panel", "controls": [ { "x@a.leaf": {} }, { "x@a.leaf": {} } ] } }"#,
            ),
        ],
        &[("ui/a.json", r#"{ "root": { "layer": 1 } }"#)],
    ]);
    assert!(stack.ui().reports.is_empty());
    assert_eq!(texts(&stack, "json_ui/invalid_names").len(), 1);
}

/// The game ignores the two members silently and commits the copy; we report each with an
/// information.
#[test]
fn overlay_members_that_are_no_object_are_ignored_with_an_info() {
    let stack = check("members_that_are_no_object");
    assert!(stack.ui().get("a", "newkey").is_none());
    assert_eq!(
        stack
            .ui()
            .origin(&"ui/a.json".to_owned())
            .unwrap()
            .pack
            .index(),
        Some(0)
    );
}

#[test]
fn a_short_name_names_a_key_of_the_base_copy_only() {
    check("short_names_of_the_base");
}

#[test]
fn an_empty_overlay_copy_is_skipped() {
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            ("ui/a.json", r#"{ "k": { "type": "panel" } }"#),
        ],
        &[("ui/a.json", "")],
    ]);
    assert!(findings(&stack).is_empty(), "{:?}", findings(&stack));
    assert!(stack.ui().reports.is_empty());
    assert_eq!(
        stack
            .ui()
            .origin(&"ui/a.json".to_owned())
            .unwrap()
            .pack
            .index(),
        Some(1)
    );
}

#[test]
fn a_file_nested_up_to_the_json_depth_limit_merges() {
    // Three JSON levels per child (`controls`, the element, its body): 40 children nest to
    // 122 levels, under the reader's limit of 128; the merge, the flattening and the checks
    // all walk that deep.
    let nested = |levels: usize| {
        let mut body = r#"{ "type": "panel" }"#.to_owned();
        for _ in 0..levels {
            body = format!(r#"{{ "type": "panel", "controls": [ {{ "c": {body} }} ] }}"#);
        }
        format!(r#"{{ "root": {body} }}"#)
    };
    let deep = nested(40);
    let overlay = r#"{ "root": { "layer": 1 } }"#;
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            ("ui/a.json", &deep),
        ],
        &[("ui/a.json", overlay)],
    ]);
    assert!(findings(&stack).is_empty(), "{:?}", findings(&stack));
    let mut depth = 0;
    let mut node = control(&stack, ROOT_NAMESPACE, "root").body();
    while let Some(child) = node
        .as_object()
        .and_then(|o| {
            o.get("controls")?
                .as_array()?
                .first()?
                .as_object()?
                .get("c")
        })
        .cloned()
    {
        depth += 1;
        node = child;
    }
    assert_eq!(depth, 40);
}

#[test]
fn an_overlay_value_of_another_shape_replaces_the_base_value() {
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            (
                "ui/a.json",
                r#"{ "k": { "type": "panel", "$a": { "x": 1 }, "$b": 2, "$c": { "x": 1 } } }"#,
            ),
        ],
        &[(
            "ui/a.json",
            r#"{ "k": { "$a": 7, "$b": { "y": 1 }, "$c": { "y": 2 } } }"#,
        )],
    ]);
    let k = control(&stack, ROOT_NAMESPACE, "k");
    // only two objects merge; a scalar over an object, or an object over a scalar, replaces
    assert_eq!(k.get("$a"), Some(&json("7")));
    assert_eq!(k.get("$b"), Some(&json(r#"{ "y": 1 }"#)));
    assert_eq!(k.get("$c"), Some(&json(r#"{ "x": 1, "y": 2 }"#)));
}

#[test]
fn the_pack_reports_are_top_first() {
    let base = [
        ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
        ("ui/a.json", r#"{ "k": { "type": "panel" } }"#),
    ];
    let stack = stack_of(&[
        &base,
        &[("ui/a.json", r#"{ "k/one": {} }"#)],
        &[("ui/a.json", r#"{ "k/two": {} }"#)],
    ]);
    let reports: Vec<(Option<usize>, &str)> = stack
        .ui()
        .reports
        .iter()
        .map(|report| (report.pack.index(), report.errors[0].args[1].as_str()))
        .collect();
    assert_eq!(reports, [(Some(0), "k/two"), (Some(1), "k/one")]);
}

#[test]
fn of_two_base_members_with_one_short_name_an_overlay_edits_the_first() {
    // The folder says "record shortName → fullKey" and not which of two keys stays; the
    // first in jsoncpp's member order is kept (inferred): it is also the definition
    // that wins the table.
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            (
                "ui/a.json",
                r#"{ "namespace": "a", "x": { "type": "panel" }, "y": { "type": "panel" },
                    "k@a.y": { "layer": 2 }, "k@a.x": { "layer": 1 } }"#,
            ),
        ],
        &[("ui/a.json", r#"{ "k": { "visible": false } }"#)],
    ]);
    let merged = file_json(&stack.ui().files["ui/a.json"]);
    let merged = merged.as_object().unwrap();
    assert_eq!(
        merged.get("k@a.x"),
        Some(&json(r#"{ "layer": 1, "visible": false }"#))
    );
    assert_eq!(merged.get("k@a.y"), Some(&json(r#"{ "layer": 2 }"#)));
    assert!(merged.get("k").is_none());
}

#[test]
fn a_merged_file_may_be_as_deep_as_one_copy_and_no_deeper() {
    // n children below `root` are 3n + 2 JSON levels. The base has 30; a path key grafts
    // `grafted` more below the deepest: 42 children are 128 levels, the limit of one copy,
    // and are accepted; 43 are 131 and the overlay is refused
    let nested = |levels: usize| {
        let mut body = r#"{ "type": "panel" }"#.to_owned();
        for _ in 0..levels {
            body = format!(r#"{{ "type": "panel", "controls": [ {{ "c": {body} }} ] }}"#);
        }
        body
    };
    let merged = |grafted: usize| {
        let base = format!(r#"{{ "root": {} }}"#, nested(30));
        let overlay = format!(r#"{{ "root{}": {} }}"#, "/c".repeat(30), nested(grafted));
        let stack = stack_of(&[
            &[
                ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
                ("ui/a.json", &base),
            ],
            &[("ui/a.json", &overlay)],
        ]);
        let mut children = 0;
        let mut node = control(&stack, ROOT_NAMESPACE, "root").body();
        while let Some(child) = node
            .as_object()
            .and_then(|o| {
                o.get("controls")?
                    .as_array()?
                    .first()?
                    .as_object()?
                    .get("c")
            })
            .cloned()
        {
            children += 1;
            node = child;
        }
        let errors: Vec<String> = stack
            .ui()
            .reports
            .iter()
            .flat_map(|report| &report.errors)
            .map(|error| error.args[1].clone())
            .collect();
        (children, errors)
    };
    assert_eq!(merged(12), (42, vec![]));
    assert_eq!(
        merged(13),
        (
            30,
            vec!["nesting too deep after the merge: 131 levels, at most 128".to_owned()]
        )
    );
}

#[test]
fn an_overlay_that_nests_the_merged_file_past_the_limit_is_refused() {
    // Each pack grafts ten more children below the deepest one through a path key. A copy is
    // bounded on its own; the merged file must be too, or sixty packs nest it 1 800 levels
    // deep and every walk over it overflows the stack.
    let nested = |levels: usize| {
        let mut body = r#"{ "type": "panel" }"#.to_owned();
        for _ in 0..levels {
            body = format!(r#"{{ "type": "panel", "controls": [ {{ "c": {body} }} ] }}"#);
        }
        body
    };
    let mut texts: Vec<Vec<(String, String)>> = vec![vec![
        (
            "ui/_ui_defs.json".to_owned(),
            r#"{ "ui_defs": ["ui/a.json"] }"#.to_owned(),
        ),
        (
            "ui/a.json".to_owned(),
            format!(r#"{{ "root": {} }}"#, nested(10)),
        ),
    ]];
    for pack in 1..=60 {
        let path = format!("root{}", "/c".repeat(10 * pack));
        texts.push(vec![(
            "ui/a.json".to_owned(),
            format!(r#"{{ "{path}": {} }}"#, nested(10)),
        )]);
    }
    let packs: Vec<Vec<(&str, &str)>> = texts
        .iter()
        .map(|files| {
            files
                .iter()
                .map(|(p, t)| (p.as_str(), t.as_str()))
                .collect()
        })
        .collect();
    let packs: Vec<&[(&str, &str)]> = packs.iter().map(Vec::as_slice).collect();
    let stack = stack_of(&packs);
    let ui = stack.ui();
    // 10 children are 32 JSON levels; packs 1 to 3 bring the file to 40 children (122
    // levels), pack 4 would make it 152 and is refused like a copy that is too deep itself
    let mut depth = 0;
    let mut node = control(&stack, ROOT_NAMESPACE, "root").body();
    while let Some(child) = node
        .as_object()
        .and_then(|o| {
            o.get("controls")?
                .as_array()?
                .first()?
                .as_object()?
                .get("c")
        })
        .cloned()
    {
        depth += 1;
        node = child;
    }
    assert_eq!(depth, 40);
    assert_eq!(ui.reports.len(), 57);
    let refused = ui
        .reports
        .iter()
        .find(|r| r.pack.index() == Some(56))
        .unwrap();
    assert_eq!(refused.errors[0].kind, UiPackErrorKind::ParseError);
    assert_eq!(
        refused.errors[0].args[1],
        "nesting too deep after the merge: 152 levels, at most 128"
    );
    // the packs above it name a child that was never grafted
    assert!(
        ui.reports
            .iter()
            .filter(|r| r.pack.index() != Some(56))
            .all(|r| r.errors[0].kind == UiPackErrorKind::MissingControl)
    );
    assert_eq!(
        ui.origin(&"ui/a.json".to_owned()).unwrap().pack.index(),
        Some(57)
    );
}
