//! The envelope around the payload: a text that is no document, the member count, the payload
//! key, and what follows the document. A file that never reaches a parser is "Missing object".

use bedrock_addon_family_block_culling::CullingRules;

use crate::common::{document, errors, fixture, missing_object, rejects};

const PAYLOAD: &str = r#"{"description": {"identifier": "a:b"}, "rules": []}"#;

/// The closing "Missing object" line, after a finding that carries a text of its own.
fn closing_missing_object() -> (&'static str, String, String) {
    missing_object("block_culling/missing_object_document_rejected", "")
}

#[test]
fn text_that_is_not_json_is_missing_object() {
    // Vanilla `BlockCullingBadJson_ParseWithCereal_ExpectFailedParsing` asserts "Missing
    // object".
    let found = errors(&rejects(&fixture("not_json.json")));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert_eq!(
        (found[0].0, found[0].2.as_str()),
        ("core/document_json", "")
    );
    assert_eq!(found[1], closing_missing_object());
    for text in ["", "[]", "5", "\"x\"", "{", "\u{0}"] {
        let found = errors(&rejects(text));
        assert_eq!(found.last(), Some(&closing_missing_object()), "{text:?}");
    }
    // Bytes that are not UTF-8, and a document nested beyond the limit.
    for bytes in [&b"\xff\xfe"[..], "[".repeat(200).as_bytes()] {
        let rejected = CullingRules_parse(bytes).unwrap_err();
        assert_eq!(
            errors(&rejected).last(),
            Some(&closing_missing_object()),
            "{bytes:?}"
        );
    }
}

/// `CullingRules::parse` of raw bytes from a user pack: the findings of a rejection.
#[allow(non_snake_case)]
fn CullingRules_parse(bytes: &[u8]) -> Result<(), bedrock_addon_core::diagnostic::Diagnostics> {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::pack_identity::PackPath;
    CullingRules::parse(
        &PackPath::from_static(crate::common::PATH),
        bytes,
        &crate::common::user_pack(),
    )
    .map(|_| ())
    .map_err(|rejected| rejected.diagnostics)
}

#[test]
fn a_byte_order_mark_is_skipped() {
    let text = format!("\u{feff}{}", document("1.21.80", "a:b", &[]));
    assert!(CullingRules_parse(text.as_bytes()).is_ok());
}

#[test]
fn a_third_root_member_is_missing_object() {
    let json = format!(
        r#"{{"format_version": "1.21.80", "minecraft:block_culling_rules": {PAYLOAD}, "extra": 1}}"#
    );
    let found = errors(&rejects(&json));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert_eq!(found[0].0, "core/document_member_count");
    assert_eq!(found[1], closing_missing_object());
    // One member is not two either.
    let found = errors(&rejects(r#"{"format_version": "1.21.80"}"#));
    assert_eq!(found[1], closing_missing_object());
}

#[test]
fn another_payload_key_is_missing_object() {
    for key in [
        "minecraft:block_culling",
        "minecraft:block_culling_rule",
        "minecraft:block_culling_ruless",
        "Minecraft:block_culling_rules",
        "block_culling_rules",
    ] {
        let json = format!(r#"{{"format_version": "1.21.80", "{key}": {PAYLOAD}}}"#);
        assert_eq!(
            errors(&rejects(&json)),
            [missing_object(
                "block_culling/missing_object_missing_payload",
                ""
            )],
            "{key}"
        );
    }
}

#[test]
fn content_after_the_document_is_ignored_with_one_info_at_its_span() {
    // Core's versioned load reads the file's root and reports the content; the
    // payload reader, which reads a slice, adds nothing.
    let valid = crate::common::latest(&[r#"{"geometry_part": {"bone": "b"}, "direction": "up"}"#]);
    let text = format!("{valid}\n garbage\n");
    let document = crate::common::load_in(&text, &crate::common::user_pack())
        .unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
    assert_eq!(document.rules.len(), 1);
    let found: Vec<_> = document.diagnostics().iter().collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].code.id(), "core/syntax");
    assert_eq!(
        found[0].severity,
        bedrock_addon_core::diagnostic::Severity::Info
    );
    let span = found[0].location.span.expect("the content's span");
    let at = span.offset as usize;
    assert_eq!(&text[at..at + span.len as usize], "garbage");
}
