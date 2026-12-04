//! Bytes that are no document: a byte-order mark, text that is not UTF-8, nesting too deep, a
//! syntax error and an empty file.

use bedrock_addon::diagnostic::{Severity, codes};
use bedrock_addon::pack::settings::{SavedSettings, WORLD_FILE};

use crate::pack::settings::common::{EMPTY_ENTRY, WORLD, closes, document, names, refused_text};

#[test]
fn a_bom_is_skipped() {
    let mut bytes = vec![0xef, 0xbb, 0xbf];
    bytes.extend_from_slice(document("\"1.21.100\"", EMPTY_ENTRY).as_bytes());
    assert_eq!(SavedSettings::parse(&bytes).unwrap().settings.len(), 1);
}

#[test]
fn bytes_that_are_not_utf8_or_nest_too_deep_or_are_no_json_fail_the_file() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for (bytes, id) in [
        (&b"\xff\xfe{}"[..], "core/syntax"),
        (deep.as_bytes(), "core/syntax"),
        (b"{\"format_version\": ", "core/document_json"),
    ] {
        let rejected = SavedSettings::parse(bytes).unwrap_err();
        assert_eq!(
            names(&rejected.diagnostics, Severity::Error),
            [id, "pack_settings/load_failed"]
        );
        closes(&rejected.diagnostics, WORLD_FILE);
    }
}

#[test]
fn a_syntax_error_carries_the_document_json_text() {
    // "Failed to parse the Minecraft Document JSON: {}" (`initAsJson`).
    for text in [
        r#"{"format_version": "1.21.100", "minecraft:pack_settings": {"settings": [}}"#,
        r#"["format_version", "1.21.100"]"#,
    ] {
        let found = refused_text(WORLD, text);
        let first = found.iter().next().unwrap();
        assert!(first.is(&codes::DOCUMENT_JSON), "{text}: {found:#?}");
        closes(&found, WORLD);
    }
}

#[test]
fn an_empty_file_fails_like_any_other() {
    let rejected = SavedSettings::parse(b"").unwrap_err();
    assert_eq!(
        names(&rejected.diagnostics, Severity::Error),
        ["core/empty_document", "pack_settings/load_failed"]
    );
    closes(&rejected.diagnostics, WORLD_FILE);
}
