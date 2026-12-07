//! The findings about bindings and the expressions they hold.

use crate::common::*;

#[test]
fn each_bad_binding_of_a_file_is_reported() {
    check("binding_rules");
}

#[test]
fn each_binding_type_requires_its_own_members() {
    let binding =
        |members: &str| format!(r#""k": {{ "type": "panel", "bindings": [ {{ {members} }} ] }}"#);
    // global (also the default) and collection need a name; an empty one is none
    for members in [
        r#""binding_type": "global""#,
        r#""binding_type": "collection", "binding_collection_name": "c""#,
        r#""binding_name": """#,
    ] {
        assert_eq!(
            one(&binding(members)).1,
            "JSON UI parse failure: Must define a binding name!",
            "{members}"
        );
    }
    // a collection binding without both gets both
    let codes =
        |members: &str| -> Vec<&str> { lint(&binding(members)).into_iter().map(|f| f.0).collect() };
    assert_eq!(
        codes(r#""binding_type": "collection""#),
        ["json_ui/no_binding_name", "json_ui/no_collection_name"]
    );
    clean(&binding(
        r##""binding_type": "collection", "binding_name": "#n", "binding_collection_name": "c""##,
    ));
    // a view binding needs neither a name nor a collection
    clean(&binding(
        r##""binding_type": "view", "source_property_name": "#s", "target_property_name": "#t""##,
    ));
    assert_eq!(
        codes(r#""binding_type": "view""#),
        [
            "json_ui/no_source_property_name",
            "json_ui/no_target_property_name"
        ]
    );
}

/// One scope flag alone is fine; the rule that forbids both is the view binding's.
#[test]
fn a_binding_may_resolve_in_one_scope() {
    let binding =
        |members: &str| format!(r#""k": {{ "type": "panel", "bindings": [ {{ {members} }} ] }}"#);
    for flags in [
        r#""resolve_ancestor_scope": true, "resolve_sibling_scope": false"#,
        r#""resolve_sibling_scope": true"#,
    ] {
        clean(&binding(&format!(
            r##""binding_type": "view", "source_property_name": "#s", "target_property_name": "#t", {flags}"##
        )));
    }
    clean(&binding(
        r##""binding_name": "#n", "resolve_ancestor_scope": true, "resolve_sibling_scope": true"##,
    ));
}

/// `none` adds no binding, an ignored entry is skipped, and so is one that is no object.
#[test]
fn a_binding_that_adds_nothing_is_not_checked() {
    let binding =
        |members: &str| format!(r#""k": {{ "type": "panel", "bindings": [ {{ {members} }} ] }}"#);
    clean(&binding(r#""binding_type": "none""#));
    clean(&binding(r#""ignored": true"#));
    clean(r#""k": { "type": "panel", "bindings": [ 5, "x", null ] }"#);
}

#[test]
fn an_unknown_binding_condition_is_reported() {
    let binding = |members: &str| {
        format!(
            r##""k": {{ "type": "panel", "bindings": [ {{ "binding_name": "#n", {members} }} ] }}"##
        )
    };
    expect(
        &binding(r#""binding_condition": "sometimes""#),
        "json_ui/binding_condition_unknown",
        "Unknown binding condition value: sometimes",
        "k/bindings/0/binding_condition",
    );
}

#[test]
fn a_binding_type_or_condition_that_is_no_string_is_reported() {
    let binding = |members: &str| {
        format!(
            r##""k": {{ "type": "panel", "bindings": [ {{ "binding_name": "#n", {members} }} ] }}"##
        )
    };
    for key in ["binding_type", "binding_condition"] {
        expect(
            &binding(&format!(r#""{key}": 5"#)),
            "json_ui/expected_string",
            "JSON UI parse failure - expected a string.",
            &format!("k/bindings/0/{key}"),
        );
    }
}

#[test]
fn every_binding_condition_of_the_game_is_known() {
    let binding = |members: &str| {
        format!(
            r##""k": {{ "type": "panel", "bindings": [ {{ "binding_name": "#n", {members} }} ] }}"##
        )
    };
    for condition in [
        "none",
        "once",
        "always",
        "always_when_visible",
        "visible",
        "visibility_changed",
    ] {
        clean(&binding(&format!(r#""binding_condition": "{condition}""#)));
    }
}

/// The game has no such operators and no message for them; we report each.
#[test]
fn operators_the_game_does_not_have_are_reported() {
    check("expression_operators");
}

#[test]
fn an_open_quote_in_an_expression_is_reported() {
    let binding = |name: &str| {
        format!(r#""k": {{ "type": "panel", "bindings": [ {{ "binding_name": "{name}" }} ] }}"#)
    };
    expect(
        &binding("(#a = 'x)"),
        "json_ui/unclosed_quotes",
        "JSON UI parse failure: Unterminated string in expression: '(#a = 'x)'",
        "k/bindings/0/binding_name",
    );
}

#[test]
fn a_bare_hash_in_an_expression_is_reported() {
    let binding = |name: &str| {
        format!(r#""k": {{ "type": "panel", "bindings": [ {{ "binding_name": "{name}" }} ] }}"#)
    };
    expect(
        &binding("(# = 1)"),
        "json_ui/bare_hash",
        "JSON UI parse failure: The # sign cannot be used without quotes around it",
        "k/bindings/0/binding_name",
    );
    // within quotes a hash is text
    clean(&binding("('%.3s' * #a)"));
}

#[test]
fn source_property_name_and_requires_are_expressions_too() {
    assert_eq!(
        one(r##""k": { "type": "panel", "bindings": [ { "binding_type": "view", "source_property_name": "(#a <= 1)", "target_property_name": "#t" } ] }"##).0,
        "core/unsupported_operator"
    );
    assert_eq!(
        one(r#""k": { "type": "panel", "variables": [ { "requires": "($a >= 1)", "$x": 1 } ] }"#).2,
        "k/variables/0/requires"
    );
    assert_eq!(
        one(r#""k": { "type": "panel", "variables": { "requires": "($a % 2)", "$x": 1 } }"#).0,
        "core/unsupported_operator"
    );
}

#[test]
fn a_string_that_is_no_expression_is_not_tokenized() {
    clean(r##""k": { "type": "panel", "bindings": [ { "binding_name": "#a >= 2" } ] }"##);
}
