//! The findings about the table as a whole: its root, its tiers and its syntax.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn a_tiers_member_that_is_no_array_rejects_the_table_with_the_games_text() {
    let d = rejects(r#"{"tiers": {}}"#);
    let finding = found_at(&d, "trade/tiers_array", Severity::Error, "tiers");
    assert_eq!(finding.code.to_string(), "\"tiers\" must be an array");
    assert_eq!(above_info(&d).len(), 1);
}

#[test]
fn a_missing_tiers_rejects_the_table_with_the_same_text() {
    let d = rejects(r#"{"tier": []}"#);
    let finding = found_at(&d, "trade/tiers_missing", Severity::Error, "");
    assert_eq!(finding.code.to_string(), "\"tiers\" must be an array");
}

#[test]
fn a_null_document_is_the_must_containt_tiers_error() {
    let d = rejects("null");
    let finding = found_at(&d, "trade/must_contain_tiers", Severity::Error, "");
    assert_eq!(
        finding.code.to_string(),
        "Trade table file must containt \"tiers\""
    );
    assert_eq!(above_info(&d).len(), 1);
}

#[test]
fn an_empty_tiers_array_is_an_error_where_the_game_loads_it_silently() {
    // The game loads an empty table with no message; this crate refuses it, in both formats.
    for version in [None, Some("1.21.30")] {
        let d = rejects(&doc(version, "[]"));
        found_at(&d, "core/invalid_value", Severity::Error, "tiers");
        assert_eq!(above_info(&d).len(), 1);
    }
}

#[test]
fn a_syntax_error_rejects_the_file() {
    let d = rejects(r#"{"tiers": [}"#);
    assert_eq!(with(&d, "core/document_json", Severity::Error).len(), 1);
}

#[test]
fn a_blank_file_is_an_empty_document() {
    let d = rejects("  \n");
    assert_eq!(with(&d, "core/empty_document", Severity::Error).len(), 1);
}

#[test]
fn a_byte_order_mark_is_skipped() {
    let text = format!("\u{feff}{}", doc(None, &flat(&[a_trade("")])));
    assert!(above_info(loads(&text).diagnostics()).is_empty());
}

#[test]
fn a_legacy_tier_that_is_no_object_rejects_the_table() {
    let d = rejects(&doc(None, "[3]"));
    found_at(&d, "core/invalid_type", Severity::Error, "tiers/0");
}

#[test]
fn the_legacy_reader_rejects_a_root_that_is_no_object() {
    // Reached through the struct's own parse (the loader's envelope probe rejects such a
    // document first, except `null`, which is the "must containt" error above).
    use bedrock_addon_core::diagnostic::Diagnostics;
    use bedrock_addon_core::version::FormatVersionInput;
    use bedrock_addon_core::versioning::{ParseCx, VersionStruct};
    use bedrock_addon_family_trade::history::v0;
    use bedrock_addon_json::JsonPath;
    use bedrock_addon_json::JsonSlice;
    let load = crate::common::cx();
    let cx = ParseCx {
        load: &load,
        written: FormatVersionInput::parse("0.0.0").unwrap(),
        original_version: v0::VERSION,
        at: JsonPath::new(),
    };
    for (text, code) in [
        ("[]", "core/invalid_type"),
        ("3", "core/invalid_type"),
        ("{", "core/syntax"),
    ] {
        let mut d = Diagnostics::default();
        assert!(v0::TradeTable::parse(JsonSlice::new(text), &cx, &mut d).is_none());
        assert_eq!(d.len(), 1, "{text}");
        let finding = d.iter().next().unwrap();
        assert_eq!(
            (finding.code.id(), finding.severity),
            (code, Severity::Error),
            "{text}"
        );
    }
}
