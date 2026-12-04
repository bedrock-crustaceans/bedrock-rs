//! Writing back as authored: what `to_json` writes for a file that loads is the file, as JSON
//! values, whatever the game makes of its members. The documents hold wrong-typed members,
//! containers of another kind, skipped and empty entries and roots of another kind.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_loading_messages::{LoadingMessages, MessageList};
use bedrock_addon_test_support::as_authored;
use bedrock_addon_test_support::json;

use super::common::{STAGES, parse};

#[test]
fn loading_messages_are_written_as_authored() {
    as_authored::<LoadingMessages>(&[
        "{}",
        r#"{"beginner_loading_messages":["a"]}"#,
        r#"{"beginner_loading_messages":[{"message": 5, "condition": true}]}"#,
        r#"{"beginner_loading_messages":[{"message":5,"condition":true,"k":1}, 7, {"condition":"x"}]}"#,
        r#"{"beginner_loading_messages":{"b":"x","a":"y"},"mid_game_loading_messages":5,"store_progress_tooltips":{"k":1}}"#,
        r#"{"mid_game_loading_messages": 5}"#,
        "[]",
        r#"["a"]"#,
        "5",
    ]);
}

#[test]
fn a_root_that_is_no_object_is_written_back_as_it_was() {
    assert_eq!(json(&parse("[1]").to_json().unwrap()), json("[1]"));
}

#[test]
fn unknown_members_are_written_back() {
    let text = STAGES.replace(
        r#""realms_loading_messages""#,
        r#""extra": [1], "note": "n", "realms_loading_messages""#,
    );
    assert_eq!(json(&parse(&text).to_json().unwrap()), json(&text));
}

#[test]
fn an_empty_loading_messages_is_written_as_an_empty_object() {
    assert_eq!(LoadingMessages::default().to_json().unwrap().trim(), "{}");
}

/// A few thousand generated files: each loads, writes text that loads back to an equal value,
/// and writes the same text again.
#[test]
fn generated_files_round_trip() {
    let elements = [
        "\"t\"",
        "7",
        "null",
        "{}",
        "[]",
        "true",
        "{\"message\": \"m\"}",
        "{\"message\": \"m\", \"condition\": \"$marketplace_not_disabled\"}",
        "{\"message\": 3, \"condition\": \"$x\", \"k\": [1]}",
        "{\"condition\": \"$x\"}",
        "{\"message\": null, \"condition\": false}",
    ];
    let lists: Vec<String> = ["null", "5", "\"s\"", "[]", "{\"k\": \"v\", \"a\": 1}"]
        .iter()
        .map(|s| (*s).to_owned())
        .chain(elements.iter().map(|e| format!("[{e}]")))
        .chain(elements.iter().map(|e| format!("[\"x\", {e}, {e}]")))
        .collect();
    let mut count = 0;
    for key in MessageList::ALL
        .map(MessageList::key)
        .into_iter()
        .chain(["store_progress_tooltips"])
    {
        for list in &lists {
            for other in [
                None,
                Some("loading_messages"),
                Some("beginner_loading_messages"),
                Some("zz"),
            ] {
                for other_list in ["[]", "[\"o\"]", "3"] {
                    let mut members = vec![format!("\"{key}\": {list}")];
                    if let Some(other) = other.filter(|other| *other != key) {
                        members.push(format!("\"{other}\": {other_list}"));
                    }
                    let text = format!("{{{}}}", members.join(", "));
                    let first = parse(&text);
                    let written = first.to_json().unwrap();
                    // As authored: no generated document is rewritten.
                    assert_eq!(json(&written), json(&text), "{text}");
                    let second = parse(&written);
                    assert_eq!(first.value(), second.value(), "{text}");
                    assert_eq!(second.to_json().unwrap(), written, "{text}");
                    for list in MessageList::ALL {
                        assert_eq!(first.tips(list), second.tips(list), "{text}");
                    }
                    assert_eq!(first.tooltips(), second.tooltips(), "{text}");
                    count += 1;
                }
            }
        }
    }
    assert!(count >= 2000, "{count} documents");
}
