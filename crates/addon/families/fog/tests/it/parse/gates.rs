//! The gates a text passes before either era's parser reads it: the JSON syntax, an empty file
//! or value, and the identifier.

use bedrock_addon_core::diagnostic::{Kind, Severity};

use crate::common::{doc, expect, expect_prefix, lines, pack, parse, rejected};

#[test]
fn a_syntax_error_is_refused_as_a_parse_error() {
    let d = rejected(parse(r#"{"format_version": "1.26.20","#, &pack()));
    expect_prefix(&d, "fog/parse_error", Severity::Error, "parse error:\n");
    assert_eq!(d.len(), 1, "{:?}", lines(&d));
}

#[test]
fn an_empty_file_is_refused_as_an_empty_resource() {
    let d = rejected(parse("", &pack()));
    expect(
        &d,
        "fog/empty_resource",
        Severity::Error,
        "The raw Json in was empty after getting resources.",
    );
}

#[test]
fn an_empty_value_is_refused_as_empty_after_parse() {
    for text in ["{}", "null", "[]"] {
        let d = rejected(parse(text, &pack()));
        expect(
            &d,
            "fog/empty_after_parse",
            Severity::Error,
            "The raw Json was empty after parse.",
        );
        assert_eq!(d.len(), 1, "{text}: {:?}", lines(&d));
    }
}

#[test]
fn the_identifier_is_read_before_the_version() {
    const TEXT: &str = "Could not parse Fog Settings Identifier";
    for text in [
        // No version either: the identifier gate comes first.
        r#"{"minecraft:fog_settings": {"description": {}}}"#.to_owned(),
        r#"{"format_version": "1.26.20", "minecraft:fog_settings": {}}"#.to_owned(),
        r#"{"format_version": "1.26.20", "other": {}}"#.to_owned(),
        r"[1]".to_owned(),
        doc("1.26.20", "").replace("\"demo:fog\"", "\"\""),
        doc("1.26.20", "").replace("\"demo:fog\"", "null"),
        doc("1.26.20", "").replace("\"demo:fog\"", "7"),
        doc("1.21.90", "").replace("\"demo:fog\"", "[]"),
    ] {
        let d = rejected(parse(&text, &pack()));
        expect(&d, "fog/no_identifier", Severity::Error, TEXT);
        assert_eq!(d.len(), 1, "{text}: {:?}", lines(&d));
    }
}

#[test]
fn a_gate_s_finding_has_no_closing_line() {
    let versioned = doc("1.21.90", "").replace("\"1.21.90\"", "7");
    for text in [doc("1.16.0", ""), versioned, "{}".to_owned()] {
        let d = rejected(parse(&text, &pack()));
        assert!(
            d.iter().all(|f| f.code.kind() != Kind::Closing),
            "{:?}",
            lines(&d)
        );
    }
}
