//! The envelope of a JSON item (`upgradeJson`, `parseDocument`): a text that is no JSON
//! object, a missing or unreadable version, a `minecraft:item` that is no object.

use crate::item::common::*;

/// The refused texts of the JSON item path, each with the errors it is refused with.
const REFUSED: [(&str, &[&str]); 5] = [
    (
        r#"{"format_version": "1.26.50", "minecraft:item": {"#,
        &["Item is an invalid json object."],
    ),
    (
        "[1, 2]",
        &[
            "failed to parse file into a json document, root value needs to be a json object",
            "Item is an invalid json object.",
        ],
    ),
    (
        r#"{"format_version": "abc", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {"minecraft:icon": "x"}}}"#,
        &[
            "document's version not found or not readable",
            "Item is an invalid json object.",
        ],
    ),
    (
        r#"{"format_version": "1.26.50"}"#,
        &[
            r#"'minecraft:item' should be a json object - it has to start with an "{" and end with a "}""#,
        ],
    ),
    (
        r#"{"format_version": "1.26.50", "minecraft:item": 5}"#,
        &[
            r#"'minecraft:item' should be a json object - it has to start with an "{" and end with a "}""#,
        ],
    ),
];

/// The JSON item path has its own texts. A syntax error is reported alone (the generic parse
/// line is not logged on this path); a root that is no object is reported, then the
/// invalid-object line; an unreadable version likewise; a missing or non-object
/// `minecraft:item` has its own line.
#[test]
fn the_json_item_path_says_what_upgrade_json_says() {
    for (text, expected) in REFUSED {
        assert_eq!(
            error_texts(&rejects(text, &third_party())),
            expected,
            "{text}"
        );
    }
}

/// Where each is told: the envelope's texts at the root, an unreadable version at
/// `format_version`, a payload that is no object at `minecraft:item`.
#[test]
fn the_json_item_path_tells_each_refusal_where_upgrade_json_does() {
    let places: [&[&str]; 5] = [
        &[""],
        &["", ""],
        &["format_version", ""],
        &[""],
        &["minecraft:item"],
    ];
    for ((text, _), expected) in REFUSED.into_iter().zip(places) {
        assert_eq!(
            error_paths(&rejects(text, &third_party())),
            expected,
            "{text}"
        );
    }
}

/// A `format_version` key written with `\u` escapes is found, and of two the first stands.
#[test]
fn an_item_with_two_format_versions_takes_the_first() {
    let text = r#"{"\u0066ormat_version":"1.26.50","format_version":"abc","minecraft:item":{"description":{"identifier":"demo:x"},"components":{}}}"#;
    let document = loads(text, &third_party());
    assert_eq!(
        document.version().written,
        Some(bedrock_addon_core::version::FormatVersion::new(1, 26, 50))
    );
}

/// The note that a number version is read from its text goes with the first member written.
#[test]
fn a_number_version_is_told_when_it_is_the_first_written() {
    let text = r#"{"format_version": 1.26, "\u0066ormat_version": "1.26.50", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {}}}"#;
    let document = loads(text, &third_party());
    let told = document
        .diagnostics()
        .iter()
        .any(|finding| finding.is(&bedrock_addon_core::diagnostic::codes::VALUE_REWRITTEN));
    assert!(told, "{:?}", document.diagnostics());
}
