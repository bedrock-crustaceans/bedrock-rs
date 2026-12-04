//! The findings a `splashes.json` earns, with the path of the member they are about.

use bedrock_addon_core::diagnostic::Severity;

use super::common::{codes, located, parse};

#[test]
fn a_can_merge_that_is_no_boolean_is_reported() {
    for written in ["1", "null", "[true]", "{}", "1.0"] {
        let doc = parse(&format!(r#"{{ "canMerge": {written}, "splashes": [] }}"#));
        assert_eq!(
            located(doc.diagnostics()),
            [("core/invalid_value", Severity::Info, "canMerge".to_owned())],
            "{written}"
        );
    }
}

#[test]
fn a_boolean_can_merge_is_not_reported() {
    assert_eq!(codes(parse(r#"{ "canMerge": false }"#).diagnostics()), []);
    assert_eq!(codes(parse(r#"{ "canMerge": true }"#).diagnostics()), []);
}

#[test]
fn a_conditional_entry_without_requires_is_reported() {
    let doc = parse(
        r#"{ "conditional": [{ "splashes": ["x"] }, 4, { "requires": [] , "splashes": ["y"] }] }"#,
    );
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "conditional/0".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "conditional/1".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "conditional/2".to_owned()
            ),
        ]
    );
}

#[test]
fn a_conditional_that_is_no_array_is_reported() {
    let doc =
        parse(r#"{ "splashes": ["a"], "conditional": { "requires": {}, "splashes": ["x"] } }"#);
    assert_eq!(
        located(doc.diagnostics()),
        [(
            "core/invalid_value",
            Severity::Info,
            "conditional".to_owned()
        )]
    );
}

#[test]
fn a_null_conditional_is_not_reported() {
    assert_eq!(codes(parse(r#"{ "conditional": null }"#).diagnostics()), []);
}

#[test]
fn requirement_categories_of_the_wrong_kind_that_the_game_accepts_are_not_reported() {
    let doc = parse(
        r#"{ "conditional": [{ "requires": { "platforms": [], "stores": 5, "treatments": [1, "t"] },
                               "splashes": ["x"] }] }"#,
    );
    assert_eq!(codes(doc.diagnostics()), []);
}

#[test]
fn a_category_of_only_non_strings_is_reported() {
    for member in ["platforms", "stores", "treatments"] {
        let doc = parse(&format!(
            r#"{{ "conditional": [{{ "requires": {{ "{member}": [1, true] }}, "splashes": ["x"] }}] }}"#
        ));
        assert_eq!(
            located(doc.diagnostics()),
            [(
                "core/invalid_value",
                Severity::Info,
                format!("conditional/0/requires/{member}")
            )],
        );
    }
}

#[test]
fn non_strings_are_reported_at_their_index() {
    let doc = parse(r#"{ "splashes": ["a", 3, true, null, {}] }"#);
    assert_eq!(
        located(doc.diagnostics()),
        (1..=4)
            .map(|i| (
                "core/invalid_value",
                Severity::Info,
                format!("splashes/{i}")
            ))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_conditional_entry_s_non_strings_are_reported_at_their_index() {
    let doc = parse(r#"{ "conditional": [{ "requires": {}, "splashes": [false, "x"] }] }"#);
    assert_eq!(
        located(doc.diagnostics()),
        [(
            "core/invalid_value",
            Severity::Info,
            "conditional/0/splashes/0".to_owned()
        )]
    );
}

#[test]
fn a_splashes_object_is_reported_as_the_wrong_type() {
    let doc = parse(r#"{ "splashes": { "b": "second", "a": "first" } }"#);
    assert_eq!(
        located(doc.diagnostics()),
        [("core/invalid_type", Severity::Info, "splashes".to_owned())]
    );
}

#[test]
fn a_splashes_scalar_is_reported_as_the_wrong_type() {
    let doc = parse(r#"{ "splashes": "one" }"#);
    assert_eq!(
        codes(doc.diagnostics()),
        [("core/invalid_type", Severity::Info)]
    );
}

#[test]
fn a_root_that_is_no_object_is_reported() {
    for root in ["3", "\"a\"", "null", "true"] {
        assert_eq!(
            codes(parse(root).diagnostics()),
            [("core/invalid_value", Severity::Info)],
            "{root}"
        );
    }
}

#[test]
fn unknown_members_are_reported_at_their_path() {
    let text = r#"{ "note": 1, "splashes": ["a"], "conditional": [{ "requires": { "trialMode": false, "why": "x" }, "splashes": [], "tag": 2 }] }"#;
    let doc = parse(text);
    assert_eq!(
        located(doc.diagnostics()),
        [
            ("core/unrecognized_field", Severity::Info, "note".to_owned()),
            (
                "core/unrecognized_field",
                Severity::Info,
                "conditional/0/tag".to_owned()
            ),
            (
                "core/unrecognized_field",
                Severity::Info,
                "conditional/0/requires/why".to_owned()
            ),
        ]
    );
}
