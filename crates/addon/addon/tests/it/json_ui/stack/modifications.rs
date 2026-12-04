//! The `modifications` an overlay applies to the arrays of a base definition.

use bedrock_addon::families::json_ui::ROOT_NAMESPACE;

use crate::json_ui::common::*;

#[test]
fn insert_back_adds_to_the_controls_by_default() {
    check("insert_back");
}

#[test]
fn insert_after_places_after_the_element_a_where_matches() {
    check("insert_after_where");
}

#[test]
fn move_before_places_before_the_target() {
    check("move_before");
}

#[test]
fn swap_exchanges_two_children() {
    check("swap");
}

#[test]
fn remove_takes_a_child_out() {
    check("remove");
}

#[test]
fn replace_puts_the_value_in_the_child_s_place() {
    check("replace");
}

#[test]
fn an_insert_value_that_is_no_array_is_one_element() {
    check("value_not_array");
}

#[test]
fn a_modification_without_array_or_control_name_is_reported() {
    check("missing_array_name");
}

#[test]
fn a_modification_without_operation_is_reported() {
    check("missing_operation");
}

#[test]
fn an_unknown_operation_is_reported() {
    check("unknown_operation");
}

#[test]
fn a_modification_without_its_condition_is_reported() {
    check("missing_condition");
}

#[test]
fn a_control_name_that_matches_no_child_is_reported() {
    check("missing_target");
}

#[test]
fn a_replace_without_value_is_reported() {
    check("missing_value");
}

/// The game drops a nested list silently; we report it with an information.
#[test]
fn modifications_below_the_definition_are_ignored_with_an_info() {
    check("nested_modifications");
}

#[test]
fn several_operations_apply_to_one_array_in_order() {
    check("several_operations");
}

#[test]
fn a_where_object_takes_the_first_element_equal_in_any_member() {
    check("where_any_member");
}

/// The game makes this a silent no-op (its inner loop never reports a match); we report
/// it with an information.
#[test]
fn an_array_where_never_matches_and_is_reported() {
    check("where_array");
}

/// The game makes this a silent no-op without a `uiPackError`; we report it with an
/// information.
#[test]
fn a_where_that_matches_nothing_is_an_info() {
    check("where_matching_nothing");
}

#[test]
fn a_scalar_where_takes_the_first_element() {
    check("where_scalar");
}

#[test]
fn the_modifications_of_a_deeper_path_apply_first() {
    check("deepest_first");
}

#[test]
fn a_move_without_target_is_missing_its_condition() {
    check("move_without_target");
}

#[test]
fn an_insert_back_without_value_is_reported() {
    check("insert_back_without_value");
}

#[test]
fn an_empty_control_name_is_no_condition() {
    check("empty_control_name");
}

#[test]
fn a_control_name_that_is_no_string_is_no_array_name() {
    check("control_name_not_a_string");
}

/// The base of the tests of an element with several members: `root`'s first child is
/// `{ "b@…", "a@…" }`.
const SEVERAL_MEMBERS: [(&str, &str); 2] = [
    ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
    (
        "ui/a.json",
        r#"{ "namespace": "a", "leaf": { "type": "label", "text": "t" },
            "root": { "type": "panel", "controls": [ { "b@a.leaf": {}, "a@a.leaf": {} }, { "z@a.leaf": {} } ] } }"#,
    ),
];

/// The children of `root` after `pack_1` applies `modifications` to a base with the children
/// `x`, `y`, `z`, and the `uiPackError` keys raised.
fn modified(modifications: &str) -> (Vec<String>, Vec<&'static str>) {
    let overlay = format!(r#"{{ "root": {{ "modifications": {modifications} }} }}"#);
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            (
                "ui/a.json",
                r#"{ "namespace": "a", "leaf": { "type": "label", "text": "t" },
                    "root": { "type": "panel", "controls": [ { "x@a.leaf": {} }, { "y@a.leaf": {} }, { "z@a.leaf": {} } ] } }"#,
            ),
        ],
        &[("ui/a.json", &overlay)],
    ]);
    let ui = stack.ui();
    let names = control(&stack, "a", "root")
        .children()
        .into_iter()
        .map(|(key, _)| key.name)
        .collect();
    let errors = ui
        .reports
        .iter()
        .flat_map(|report| &report.errors)
        .map(|error| error.kind.key())
        .collect();
    (names, errors)
}

fn names(modifications: &str) -> String {
    let (names, errors) = modified(modifications);
    assert!(errors.is_empty(), "{modifications}: {errors:?}");
    names.join(",")
}

const NEW: &str = r#"{ "n@a.leaf": {} }"#;

#[test]
fn every_operation_places_its_element() {
    let op = |operation: &str, rest: &str| {
        names(&format!(
            r#"[ {{ "control_name": "y", "operation": "{operation}"{rest} }} ]"#
        ))
    };
    let value = format!(r#", "value": {NEW}"#);
    assert_eq!(op("insert_back", &value), "x,y,z,n");
    assert_eq!(op("insert_front", &value), "n,x,y,z");
    assert_eq!(op("insert_after", &value), "x,y,n,z");
    assert_eq!(op("insert_before", &value), "x,n,y,z");
    assert_eq!(op("move_back", ""), "x,z,y");
    assert_eq!(op("move_front", ""), "y,x,z");
    assert_eq!(op("move_after", r#", "target_control": "z""#), "x,z,y");
    assert_eq!(op("move_before", r#", "target_control": "x""#), "y,x,z");
    assert_eq!(op("swap", r#", "target_control": "x""#), "y,x,z");
    assert_eq!(op("remove", ""), "x,z");
    assert_eq!(op("replace", &value), "x,n,z");
}

/// A `target` is a where-style condition: a scalar one takes the first element.
#[test]
fn a_target_is_a_where_condition() {
    assert_eq!(
        names(r#"[ { "control_name": "x", "operation": "move_after", "target": "any" } ]"#),
        "x,y,z"
    );
}

#[test]
fn moving_an_element_next_to_itself_changes_nothing() {
    assert_eq!(
        names(r#"[ { "control_name": "y", "operation": "move_after", "target_control": "y" } ]"#),
        "x,y,z"
    );
}

#[test]
fn modifications_that_are_no_array_are_ignored() {
    assert_eq!(
        names(r#"{ "control_name": "x", "operation": "remove" }"#),
        "x,y,z"
    );
}

#[test]
fn an_explicit_array_name_is_used_with_a_control_name() {
    // `array_name` given beside `control_name` is used as written: no `x` in `bindings`
    let (names, errors) =
        modified(r#"[ { "control_name": "x", "array_name": "bindings", "operation": "remove" } ]"#);
    assert_eq!(names.join(","), "x,y,z");
    assert_eq!(errors, ["uiPackError.missingControlTarget"]);
}

/// An empty `array_name` is the default, `controls`.
#[test]
fn an_empty_array_name_is_the_controls() {
    assert_eq!(
        names(r#"[ { "control_name": "x", "array_name": "", "operation": "remove" } ]"#),
        "y,z"
    );
}

/// The `uiPackError` keys one modification entry raises against the base of `modified`.
fn errors_of(entry: &str) -> Vec<&'static str> {
    modified(&format!("[ {entry} ]")).1
}

/// The condition, for every operation that needs one; a null `where` is no condition.
#[test]
fn an_operation_without_its_condition_is_missing_one() {
    for operation in [
        "insert_after",
        "insert_before",
        "move_back",
        "move_front",
        "remove",
        "replace",
    ] {
        let entry = format!(
            r#"{{ "array_name": "controls", "operation": "{operation}", "value": {NEW} }}"#
        );
        assert_eq!(
            errors_of(&entry),
            ["uiPackError.missingCondition"],
            "{operation}"
        );
    }
    assert_eq!(
        errors_of(r#"{ "array_name": "controls", "where": null, "operation": "remove" }"#),
        ["uiPackError.missingCondition"]
    );
}

/// A move or a swap needs a second condition, its target; an empty target name is none.
#[test]
fn a_move_or_swap_without_a_target_is_missing_a_condition() {
    for operation in ["move_after", "move_before", "swap"] {
        let entry = format!(r#"{{ "control_name": "x", "operation": "{operation}" }}"#);
        assert_eq!(
            errors_of(&entry),
            ["uiPackError.missingCondition"],
            "{operation}"
        );
        let entry = format!(
            r#"{{ "control_name": "x", "operation": "{operation}", "target_control": "" }}"#
        );
        assert_eq!(
            errors_of(&entry),
            ["uiPackError.missingCondition"],
            "{operation}"
        );
    }
}

#[test]
fn a_target_name_that_matches_nothing_is_a_missing_target() {
    for operation in ["move_after", "move_before", "swap"] {
        let entry = format!(
            r#"{{ "control_name": "x", "operation": "{operation}", "target_control": "nope" }}"#
        );
        assert_eq!(
            errors_of(&entry),
            ["uiPackError.missingControlTarget"],
            "{operation}"
        );
    }
}

/// The value, for every insert and for replace; a null value is none.
#[test]
fn an_insert_or_replace_without_a_value_is_missing_one() {
    for operation in [
        "insert_back",
        "insert_front",
        "insert_after",
        "insert_before",
        "replace",
    ] {
        let entry = format!(r#"{{ "control_name": "x", "operation": "{operation}" }}"#);
        assert_eq!(
            errors_of(&entry),
            ["uiPackError.missingValue"],
            "{operation}"
        );
        let entry =
            format!(r#"{{ "control_name": "x", "operation": "{operation}", "value": null }}"#);
        assert_eq!(
            errors_of(&entry),
            ["uiPackError.missingValue"],
            "{operation}"
        );
    }
}

#[test]
fn an_operation_that_needs_no_value_asks_for_none() {
    for operation in ["move_back", "move_front", "remove"] {
        let entry = format!(r#"{{ "control_name": "x", "operation": "{operation}" }}"#);
        assert!(errors_of(&entry).is_empty(), "{operation}");
    }
}

#[test]
fn an_empty_operation_is_missing() {
    assert_eq!(
        errors_of(r#"{ "control_name": "x", "operation": "" }"#),
        ["uiPackError.missingOperation"]
    );
}

#[test]
fn an_empty_array_name_without_a_control_name_is_missing() {
    assert_eq!(
        errors_of(r#"{ "where": { "a": 1 }, "array_name": "", "operation": "remove" }"#),
        ["uiPackError.missingArrayName"]
    );
}

#[test]
fn every_failing_modification_of_a_list_is_reported() {
    assert_eq!(
        errors_of(r#"{ "control_name": "x" }, { "control_name": "nope", "operation": "remove" }"#),
        [
            "uiPackError.missingOperation",
            "uiPackError.missingControlTarget"
        ]
    );
}

#[test]
fn a_where_object_matches_on_one_equal_member_only() {
    let removed = |condition: &str| {
        let overlay = format!(
            r#"{{ "root": {{ "modifications": [ {{ "array_name": "bindings", "operation": "remove", "where": {condition} }} ] }} }}"#
        );
        let stack = stack_of(&[
            &[
                ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
                (
                    "ui/a.json",
                    r##"{ "root": { "type": "panel", "bindings": [ { "binding_name": "#a" }, null, { "binding_name": "#b", "binding_condition": "once" } ] } }"##,
                ),
            ],
            &[("ui/a.json", &overlay)],
        ]);
        let left = control(&stack, ROOT_NAMESPACE, "root")
            .get("bindings")
            .unwrap()
            .as_array()
            .unwrap()
            .len();
        (left, texts(&stack, "core/unmatched_condition").len())
    };
    assert_eq!(removed(r##"{ "binding_name": "#b" }"##), (2, 0));
    // a member with another value, or one the element lacks, is no match
    assert_eq!(removed(r##"{ "binding_name": "#c" }"##), (3, 1));
    assert_eq!(removed(r#"{ "missing": 1 }"#), (3, 1));
    assert_eq!(removed("{}"), (3, 1));
    // any other non-null type takes the first element; an empty array has none
    assert_eq!(removed("7"), (2, 0));
    assert_eq!(removed("[]"), (3, 1));
}

#[test]
fn a_scalar_where_on_an_empty_array_matches_nothing() {
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            ("ui/a.json", r#"{ "root": { "type": "panel" } }"#),
        ],
        &[(
            "ui/a.json",
            r#"{ "root": { "modifications": [ { "array_name": "bindings", "operation": "remove", "where": true } ] } }"#,
        )],
    ]);
    assert_eq!(texts(&stack, "core/unmatched_condition").len(), 1);
    // no array is invented where nothing was inserted
    assert!(
        control(&stack, ROOT_NAMESPACE, "root")
            .get("bindings")
            .is_none()
    );
}

#[test]
fn an_insert_creates_the_array() {
    let stack = stack_of(&[
        &[
            ("ui/_ui_defs.json", r#"{ "ui_defs": ["ui/a.json"] }"#),
            ("ui/a.json", r#"{ "root": { "type": "panel" } }"#),
        ],
        &[(
            "ui/a.json",
            r##"{ "root": { "modifications": [ { "array_name": "bindings", "operation": "insert_back", "value": { "binding_name": "#n" } } ] } }"##,
        )],
    ]);
    let bindings = control(&stack, ROOT_NAMESPACE, "root")
        .get("bindings")
        .unwrap();
    assert_eq!(bindings.as_array().unwrap().len(), 1);
}

/// jsoncpp iterates an object by key: of `{ "b@…", "a@…" }` the first member is `a`.
#[test]
fn the_name_of_an_element_with_several_members_is_its_first_in_key_order() {
    let removing = |name: &str| {
        let overlay = format!(
            r#"{{ "root": {{ "modifications": [ {{ "control_name": "{name}", "operation": "remove" }} ] }} }}"#
        );
        let stack = stack_of(&[&SEVERAL_MEMBERS, &[("ui/a.json", &overlay)]]);
        (
            control(&stack, "a", "root").children().len(),
            stack.ui().reports.len(),
        )
    };
    assert_eq!(removing("a"), (1, 0));
    assert_eq!(removing("b"), (2, 1));
}

/// A path key descends by the same name as a modification, into that member.
#[test]
fn a_path_key_names_an_element_with_several_members_by_its_first() {
    let stack = stack_of(&[
        &SEVERAL_MEMBERS,
        &[("ui/a.json", r#"{ "root/a": { "layer": 4 } }"#)],
    ]);
    let children = control(&stack, "a", "root").children();
    assert_eq!(children[0].0.name, "a");
    assert_eq!(children[0].1, &json(r#"{ "layer": 4 }"#));
    assert!(stack.ui().reports.is_empty());
}
