//! The text around the description: JSON syntax and comments, a root with nothing to read, and
//! the payload's `description`.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

#[test]
fn comments_before_the_root_and_inside_it_are_read_over() {
    let text = format!(
        "// a line comment\n/* a block */ {{\"format_version\": \"1.10.0\", /* here */ \"{PAYLOAD}\": // and here\n {{\"description\": /* too */ {{\"identifier\": \"demo:ghost\"}}}}}}"
    );
    silent(loaded(attachable(&text, &cx())).diagnostics());
}

/// The one finding is the syntax error, at the root of the file.
#[test]
fn text_that_is_no_json_is_refused_as_a_syntax_error() {
    let text = r#"{"format_version": "1.10.0", "#;
    let d = rejected(attachable(text, &cx()));
    assert_eq!(d.len(), 1, "{}", lines(&d).join("\n"));
    let found = find(&d, "core/syntax", Severity::Error).expect("a syntax error");
    assert_eq!(found.location.json_path.to_string(), "");
    assert_eq!(
        found
            .location
            .path
            .as_ref()
            .map(bedrock_addon_core::pack_identity::PackPath::as_str),
        Some(PATH)
    );
}

/// An empty object, `null`, an array and a number hold nothing the family reads.
#[test]
fn a_root_that_is_no_object_or_an_empty_one_has_nothing_to_parse() {
    for text in ["{}", "null", "[]", "3"] {
        let d = rejected(attachable(text, &cx()));
        expect(
            &d,
            "visual/nothing_to_parse",
            Severity::Error,
            "nothing to parse in",
        );
    }
}

#[test]
fn a_payload_without_a_description_is_refused() {
    let text = format!(r#"{{"format_version": "1.10.0", "{PAYLOAD}": {{}}}}"#);
    let d = rejected(attachable(&text, &cx()));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child description not found",
    );
}

#[test]
fn a_description_that_is_no_object_is_the_wrong_type() {
    let text = format!(r#"{{"format_version": "1.10.0", "{PAYLOAD}": {{"description": 3}}}}"#);
    let d = rejected(attachable(&text, &cx()));
    expect(
        &d,
        "core/unknown_child_option",
        Severity::Error,
        &format!("{TYPE_ERROR}object"),
    );
}
