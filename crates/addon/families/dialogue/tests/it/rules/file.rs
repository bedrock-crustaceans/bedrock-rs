//! The rules of the file's envelope, in the game's order, and the file each text names.

use crate::common::*;

#[test]
fn the_file_rules_are_checked_in_the_game_s_order() {
    // The version before the payload, the payload before `scenes`; one text each.
    let no_version = rejected("{}");
    assert_eq!(
        error_texts(&no_version),
        ["JSON: a.json has an error: \n Couldn't find 'format_version' property."]
    );
    assert_eq!(
        codes_at(&no_version),
        [at(
            "dialogue/no_format_version_missing_format_version",
            "format_version"
        )]
    );
    let low_version = rejected(r#"{"format_version": "1.13.9"}"#);
    assert_eq!(
        error_texts(&low_version),
        [
            "JSON: a.json has an error: \n 'format_version' was out of range of expected values. Must be greater than 1.14.0"
        ]
    );
    assert_eq!(
        codes_at(&low_version),
        [at("dialogue/out_of_range", "format_version")]
    );
    let no_payload = rejected(r#"{"format_version": "1.14.0"}"#);
    assert_eq!(
        error_texts(&no_payload),
        ["JSON: a.json has an error: \n Couldn't find 'minecraft:npc_dialogue' object."]
    );
    assert_eq!(
        codes_at(&no_payload),
        [at("dialogue/no_payload", "minecraft:npc_dialogue")]
    );
}

#[test]
fn a_finding_s_text_names_the_file_s_stem_without_folders_or_the_last_extension() {
    let registry = registry_of(vec![
        ("dialogue/sub/deep/x.y.json".to_owned(), b"[]".to_vec()),
        ("dialogue/plain.json".to_owned(), b"[]".to_vec()),
    ]);
    let mut texts: Vec<String> = registry.diagnostics().map(|d| d.code.to_string()).collect();
    texts.sort();
    assert_eq!(
        texts,
        [
            "JSON: plain.json has an error: \n Root value is not a object",
            "JSON: x.y.json has an error: \n Root value is not a object",
        ]
    );
}
