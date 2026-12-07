//! The findings about what a control is made of: its type, its children, and the definitions
//! it names.

use bedrock_addon_family_json_ui::{ControlKind, ControlType};

use crate::common::*;

#[test]
fn a_control_of_an_unknown_type_is_reported() {
    let stack = check("unknown_type");
    assert_eq!(control(&stack, "a", "k").kind(), ControlKind::Unknown);
}

#[test]
fn every_control_type_of_the_game_is_known() {
    assert_eq!(ControlType::ALL.len(), 24);
    for (control_type, name) in ControlType::ALL {
        clean(&format!(r#""k": {{ "type": "{name}" }}"#));
        assert_eq!(ControlType::from_name(name), Some(*control_type));
    }
}

#[test]
fn a_type_is_reported_where_it_is_written() {
    // once, at the base; the derived definition inherits the bad type silently
    expect(
        r#""bad": { "type": "nope" }, "k@a.bad": { "layer": 1 }"#,
        "json_ui/type_not_recognized",
        "Type 'nope' not recognized for control: bad",
        "bad/type",
    );
}

#[test]
fn a_type_that_is_no_string_is_reported() {
    expect(
        r#""k": { "type": 5 }"#,
        "json_ui/expected_string",
        "JSON UI parse failure - expected a string.",
        "k/type",
    );
}

/// A variable is the game's to resolve.
#[test]
fn a_type_from_a_variable_is_not_checked() {
    clean(r#""k": { "type": "$kind" }"#);
}

#[test]
fn a_definition_without_type_or_base_is_no_finding() {
    // "type not specified" fires only when a base did not resolve: a plain typeless definition is one others
    // inherit from
    clean(r#""mixin": { "size": [1, 1] }, "k@a.mixin": { "type": "panel" }"#);
}

#[test]
fn a_child_that_cannot_be_created_is_reported_with_its_parent() {
    // the parent's "failed to create child" follows a child's type finding
    let found = lint(
        r#""p": { "type": "panel", "controls": [ { "c": { "type": "nope" } }, { "d@a.missing": {} }, { "e@a.p": {} } ] }"#,
    );
    let codes: Vec<&str> = found.iter().map(|f| f.0).collect();
    assert_eq!(
        codes,
        [
            "json_ui/type_not_recognized",
            "json_ui/child_not_created",
            "json_ui/type_not_specified",
            "json_ui/child_not_created",
        ]
    );
    assert_eq!(found[0].2, "p/controls/0/c/type");
    assert_eq!(found[2].2, "p/controls/1/d@a.missing");
}

/// 1.26.70 dropped the assert that said it: the parent's failure is the crate's own finding.
#[test]
fn the_parent_of_a_child_that_cannot_be_created_has_no_line_of_the_game() {
    let stack = one_file(
        r#"{ "namespace": "a", "p": { "type": "panel", "controls": [ { "c": { "type": "nope" } } ] } }"#,
    );
    let parent_failure = stack
        .ui()
        .diagnostics()
        .find(|finding| finding.code.id() == "json_ui/child_not_created")
        .expect("the parent's failure is reported");
    assert_eq!(parent_failure.vanilla(), None);
}

/// A child whose base carries a variable is the game's to resolve.
#[test]
fn a_child_whose_base_is_a_variable_is_not_checked() {
    clean(r#""p": { "type": "panel", "controls": [ { "c@$some.thing": {} } ] }"#);
}

#[test]
fn a_child_is_checked_with_the_type_it_inherits() {
    expect(
        r#""leaf": { "type": "label", "text": "t" }, "p": { "type": "panel", "controls": [ { "c@a.leaf": { "button_mappings": [] } } ] }"#,
        "core/unused_property",
        "property not read by this control type",
        "p/controls/0/c@a.leaf/button_mappings",
    );
}

#[test]
fn creation_only_texts_are_never_raised() {
    // three texts have no static condition: an internal fallback, a root that a screen
    // asks for, and a cycler without the component the factory always adds
    let found = lint(
        r#""a": { "type": "nope" }, "b": { "type": "image_cycler", "images": [] }, "c": { "type": "label_cycler", "text_labels": [] }"#,
    );
    // only the unknown type of `a`
    let found: Vec<(&str, &str)> = found
        .iter()
        .map(|(code, _, at)| (*code, at.as_str()))
        .collect();
    assert_eq!(found, [("json_ui/type_not_recognized", "a/type")]);
}

#[test]
fn an_anim_reference_must_name_a_definition() {
    let anims = |entries: &str| {
        format!(
            r#""fade": {{ "anim_type": "alpha", "from": 0, "to": 1 }}, "k": {{ "type": "panel", "anims": {entries} }}"#
        )
    };
    clean(&anims(
        r#"[ "@a.fade", "a.fade", "fade", "@fade", "$dynamic" ]"#,
    ));
    let found = one(&anims(r#"[ "@a.fade", "@a.gone" ]"#));
    assert_eq!(found.0, "json_ui/invalid_anim_reference");
    assert_eq!(found.1, "JSON UI parse failure: Invalid anim reference!");
    assert_eq!(found.2, "k/anims/1");
    assert_eq!(one(&anims("[ 5 ]")).0, "json_ui/invalid_anim_reference");
}

#[test]
fn anims_that_are_no_array_are_reported() {
    let found = one(
        r#""fade": { "anim_type": "alpha", "from": 0, "to": 1 }, "k": { "type": "panel", "anims": "@a.fade" }"#,
    );
    assert_eq!(found.1, "JSON UI parse failure - expected an array.");
}

#[test]
fn a_grid_item_template_must_name_a_definition() {
    clean(
        r#""item": { "type": "panel" }, "k": { "type": "grid", "grid_item_template": "a.item" }"#,
    );
    clean(r#""k": { "type": "grid", "grid_item_template": "$template" }"#);
    expect(
        r#""k": { "type": "grid", "grid_item_template": "a.gone" }"#,
        "json_ui/grid_item_template_not_created",
        "gridItemTemplate control tree could not be created! Control: k",
        "k/grid_item_template",
    );
}

/// A stack of one pack with `common.json` and `screen.json`, and the texts it raises.
fn two_files(common: &str, screen: &str) -> Vec<String> {
    two_files_found(common, screen)
        .into_iter()
        .map(|(_, text)| text)
        .collect()
}

/// The codes the pack of [`two_files`] raises.
fn two_files_codes(common: &str, screen: &str) -> Vec<&'static str> {
    two_files_found(common, screen)
        .into_iter()
        .map(|(code, _)| code)
        .collect()
}

/// The findings of the pack of [`two_files`], `(code, text)`.
fn two_files_found(common: &str, screen: &str) -> Vec<(&'static str, String)> {
    let stack = pack_with(&[
        (
            "ui/_ui_defs.json",
            r#"{ "ui_defs": ["ui/common.json", "ui/screen.json"] }"#,
        ),
        ("ui/common.json", common),
        ("ui/screen.json", screen),
    ]);
    findings(&stack)
        .into_iter()
        .map(|(code, _, text)| (code, text))
        .collect()
}

#[test]
fn an_unqualified_child_base_falls_back_to_the_namespace_of_the_parents_base() {
    // vanilla's command_block_screen.json: `default@close_button_panel` under
    // `minimize@common.close_button`, with `close_button_panel` defined in `common`
    let common = r#"{ "namespace": "common",
        "close_button": { "type": "button" },
        "close_button_panel": { "type": "panel" } }"#;
    let screen = |extra: &str| {
        format!(
            r#"{{ "namespace": "command_block" {extra},
                "minimize@common.close_button": {{ "controls": [
                    {{ "default@close_button_panel": {{ "text": "t" }} }} ] }} }}"#
        )
    };
    // found in `common`: a panel, which does not read `text`
    assert_eq!(
        two_files(common, &screen("")),
        ["property not read by this control type"]
    );
    // the file's own namespace comes first: there it is a label, which reads `text`
    let own = r#", "close_button_panel": { "type": "label" }"#;
    assert!(two_files(common, &screen(own)).is_empty());
    // both miss: the child cannot be created
    let cannot_be_created = ["json_ui/type_not_specified", "json_ui/child_not_created"];
    let missing = r#"{ "namespace": "common", "close_button": { "type": "button" } }"#;
    assert_eq!(two_files_codes(missing, &screen("")), cannot_be_created);
    let texts = two_files(missing, &screen(""));
    assert_eq!(
        texts[0],
        "Type not specified (or @-base not found) for control: default"
    );
    // a parent without a base in another namespace gives no second place to look
    let plain = r#"{ "namespace": "command_block",
        "minimize": { "type": "button", "controls": [ { "default@close_button_panel": {} } ] } }"#;
    assert_eq!(two_files_codes(common, plain), cannot_be_created);
    // a qualified reference is looked up where it says, and nowhere else
    let qualified = r#"{ "namespace": "command_block",
        "minimize@common.close_button": { "controls": [ { "default@command_block.close_button_panel": {} } ] } }"#;
    assert_eq!(two_files_codes(common, qualified), cannot_be_created);
}
