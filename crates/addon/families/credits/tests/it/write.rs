//! Writing back as authored: what `to_json` writes for a file that loads is the file, as JSON
//! values, whatever the game makes of its members. The documents hold wrong-typed members,
//! containers of another kind, skipped and empty entries and roots of another kind.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_credits::Credits;
use bedrock_addon_test_support::as_authored;
use bedrock_addon_test_support::json;

use super::common::{CREDITS, parse};

#[test]
fn credits_are_written_as_authored() {
    as_authored::<Credits>(&[
        "[]",
        r#"[{"section":"A"}]"#,
        r#"[{"section": 5}]"#,
        r#"[{"section":"A","disciplines":[{"discipline": true}]}]"#,
        r#"[{"section":"A","disciplines":[{"discipline":"d","titles":[{"title":"t","names":[1,"x",true]}]}]}]"#,
        r#"[{"section":"A","disciplines":[{"discipline":"d","titles":[{"title":"t","names":"n"}]}]}]"#,
        r#"[{"section":"A","disciplines":7}]"#,
        r#"[{"section":5,"disciplines":[{"discipline":true,"titles":[{"title":null,"names":[1,"x",true]}]}]}]"#,
        r#"[{"section":"A","disciplines":7}, {}, 3, {"section":"B","disciplines":[{}, {"discipline":"d","titles":[{"title":"t","names":"n"}, 4]}]}]"#,
        "{}",
        "5",
    ]);
}

#[test]
fn a_credits_file_is_written_back_as_it_was_read() {
    assert_eq!(json(&parse(CREDITS).to_json().unwrap()), json(CREDITS));
}

#[test]
fn a_root_object_is_written_back_as_an_object() {
    assert_eq!(parse("{}").to_json().unwrap().trim(), "{}");
}

#[test]
fn unknown_members_and_absent_members_are_written_back_as_they_were() {
    let text = r#"[ { "note": 1 }, { "section": "s", "disciplines": [ { "x": [] , "titles": [ { "names": [], "y": {} } ] } ] } ]"#;
    let doc = parse(text);
    assert_eq!(json(&doc.to_json().unwrap()), json(text));
}

#[test]
fn an_empty_credits_is_written_as_an_empty_array() {
    assert_eq!(Credits::default().to_json().unwrap().trim(), "[]");
}

/// Every combination of member types: each file loads, is written as authored, loads again to
/// an equal value, and is written the same text again.
#[test]
fn generated_credits_round_trip() {
    let values = [
        "\"t\"",
        "3",
        "null",
        "true",
        "[]",
        "{}",
        "[\"a\", 1]",
        "[{\"k\": 1}]",
    ];
    let mut count = 0;
    for section in values {
        for disciplines in values {
            for titles in values {
                for names in values {
                    let text = format!(
                        r#"[{{"section": {section}, "disciplines": {disciplines}}}, {{"e": 1, "disciplines": [{{"discipline": {section}, "titles": {titles}}}, {{"titles": [{{"title": {titles}, "names": {names}}}]}}]}}]"#
                    );
                    let first = parse(&text);
                    let written = first.to_json().unwrap();
                    // As authored: no generated document is rewritten.
                    assert_eq!(json(&written), json(&text), "{text}");
                    let second = parse(&written);
                    assert_eq!(first.value(), second.value(), "{text}");
                    assert_eq!(second.to_json().unwrap(), written, "{text}");
                    count += 1;
                }
            }
        }
    }
    assert!(count >= 4000, "{count} documents");
}
