//! Writing a shifts document back.

use super::common::*;

#[test]
fn the_games_document_writes_back_what_it_read() {
    let document = loads(SEASONS);
    let written = document.to_json().unwrap();
    let again = loads(&written);
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn the_written_document_is_the_one_read() {
    let written = loads(SEASONS).to_json().unwrap();
    let json: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(&written).unwrap();
    let expected: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(SEASONS).unwrap();
    assert_eq!(json, expected);
}
