//! Writing a server sound definitions document back.

use super::common::*;

#[test]
fn the_document_writes_back_what_it_read() {
    let document = loads(&file(&format!("{CLICK}, {FULL}")));
    let written = document.to_json().unwrap();
    let again = loads(&written);
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn nothing_the_author_did_not_write_is_written() {
    let minimal = loads(&file(CLICK)).to_json().unwrap();
    let json: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(&minimal).unwrap();
    let expected: bedrock_addon_json::Value =
        bedrock_addon_json::from_str_jsonc(&file(CLICK)).unwrap();
    assert_eq!(json, expected);
}
