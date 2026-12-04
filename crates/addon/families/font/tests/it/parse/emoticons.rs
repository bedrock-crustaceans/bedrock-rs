//! Reading a `font/emoticons.json`: its entries, their codes, and what the game skips.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_font::EmoticonList;

use crate::common::{SKIPPED_EMOTICONS, emoticons, located, shown};

#[test]
fn a_code_written_as_the_character_itself_registers_nothing() {
    let doc = emoticons("[{ \"name\": \":a:\", \"code\": \"\u{E100}\" }, 3]");
    assert!(doc.code_points().is_empty(), "no emoticon is registered");
    assert_eq!(
        located(doc.diagnostics()),
        [
            ("core/invalid_value", Severity::Info, "0/code".to_owned()),
            ("core/invalid_value", Severity::Info, "0/name".to_owned()),
            ("core/invalid_value", Severity::Info, "1".to_owned()),
        ]
    );
    assert_eq!(
        doc.emoticons.len(),
        1,
        "the element that is no object is not held"
    );
}

/// A code is registered with the number its text starts with; one that starts with none is
/// reported and registers nothing.
#[test]
fn an_emoticon_is_registered_with_the_number_its_code_starts_with() {
    let doc = emoticons(
        r#"[{ "name": "b", "code": "E001zz" }, { "name": "c", "code": "zz" }, { "name": "d", "code": "0x" }]"#,
    );
    let registered: Vec<(&str, i32)> = doc.code_points().into_iter().collect();
    assert_eq!(registered, [("b", 0xE001), ("d", 0)]);
    assert_eq!(
        located(doc.diagnostics()),
        [("core/invalid_value", Severity::Info, "1/code".to_owned())]
    );
}

#[test]
fn codes_are_read_as_strtol_reads_base_sixteen() {
    let code_point = |code: &str| {
        let text = format!(
            r#"[{{ "name": "n", "code": {} }}]"#,
            bedrock_addon_json::compact_text(&bedrock_addon_json::Value::from(code)).unwrap()
        );
        emoticons(&text).emoticons[0].code_point()
    };
    for (code, want) in [
        ("0xE100", Some(0xE100)),
        ("0XE100", Some(0xE100)),
        ("e100", Some(0xE100)),
        (" \t\n0x1f", Some(0x1F)),
        ("+7", Some(7)),
        ("-7", Some(-7)),
        ("-0x10", Some(-16)),
        ("0x", Some(0)),
        ("0xg", Some(0)),
        ("12 34", Some(0x12)),
        ("7FFFFFFF", Some(i32::MAX)),
        ("80000000", None),
        ("-80000000", Some(i32::MIN)),
        ("-80000001", None),
        ("FFFFFFFFFFFFFFFFFFFFFFFFFFFF", None),
        ("", None),
        ("x10", None),
        ("--1", None),
        ("0x-1", Some(0)),
        ("\u{E100}", None),
    ] {
        assert_eq!(code_point(code), want, "{code:?}");
    }
}

#[test]
fn entries_the_game_skips_or_never_matches_are_reported() {
    let doc = emoticons(SKIPPED_EMOTICONS);
    assert_eq!(
        located(doc.diagnostics()),
        [
            ("core/invalid_value", Severity::Info, "0".to_owned()),
            ("core/invalid_value", Severity::Info, "1".to_owned()),
            ("core/invalid_value", Severity::Info, "2".to_owned()),
            ("core/invalid_value", Severity::Info, "3".to_owned()),
            ("core/invalid_value", Severity::Info, "4".to_owned()),
            ("core/invalid_value", Severity::Info, "5/name".to_owned()),
            ("core/invalid_value", Severity::Info, "6/name".to_owned()),
            (
                "core/unrecognized_field",
                Severity::Info,
                "7/tag".to_owned()
            ),
        ]
    );
    assert_eq!(doc.emoticons.len(), 3);
}

#[test]
fn an_emoticon_list_whose_root_is_no_array_holds_no_emoticon() {
    let doc = emoticons(r#"{ "name": "a", "code": "0x1" }"#);
    assert!(doc.emoticons.is_empty());
    assert_eq!(
        located(doc.diagnostics()),
        [("core/syntax", Severity::Info, String::new())]
    );
}

/// The file is refused; the text is the game's developer-log assert: an information.
#[test]
fn an_emoticon_list_that_is_no_json_is_refused() {
    let rejected = EmoticonList::parse(
        &PackPath::from_static("font/emoticons.json"),
        b"[ nope",
        &LoadContext::detached(),
    )
    .unwrap_err();
    assert_eq!(
        rejected.diagnostics.iter().map(shown).collect::<Vec<_>>(),
        [(
            "font/malformed",
            Severity::Info,
            "Malformed JSON".to_owned()
        )]
    );
}
