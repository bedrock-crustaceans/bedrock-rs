//! Writing back as authored: what `to_json` writes for a file that loads is the file, as JSON
//! values, whatever the game makes of its members. The documents hold wrong-typed members,
//! containers of another kind, skipped and empty entries and roots of another kind.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_splashes::{SplashClient, Splashes};
use bedrock_addon_test_support::as_authored;
use bedrock_addon_test_support::json;

use super::common::{located, parse};

#[test]
fn splashes_are_written_as_authored() {
    as_authored::<Splashes>(&[
        "{}",
        r#"{"splashes":["a"]}"#,
        r#"{"canMerge":"true","splashes":{"k":"v"},"conditional":5,"x":1}"#,
        r#"["b"]"#,
        "5",
    ]);
}

#[test]
fn a_root_that_is_no_object_is_written_back_as_it_was() {
    for root in ["3", "\"a\"", "null", "true"] {
        assert_eq!(json(&parse(root).to_json().unwrap()), json(root));
    }
}

#[test]
fn every_member_is_written_back_including_the_unknown_ones() {
    let text = r#"{ "note": 1, "splashes": ["a"], "conditional": [{ "requires": { "trialMode": false, "why": "x" }, "splashes": [], "tag": 2 }] }"#;
    assert_eq!(json(&parse(text).to_json().unwrap()), json(text));
}

#[test]
fn an_empty_splashes_is_written_as_an_empty_object() {
    assert_eq!(Splashes::default().to_json().unwrap().trim(), "{}");
}

/// A few thousand generated copies: each loads, writes text that loads back to an equal
/// value with the same findings, and takes the same step on a pool.
#[test]
fn generated_copies_round_trip() {
    let scalars = [
        "true",
        "false",
        "null",
        "1",
        "1.5",
        "\"true\"",
        "\"x\"",
        "[]",
        "{}",
        "[\"a\", 2]",
        "{\"k\": \"v\"}",
    ];
    let mut count = 0;
    for can_merge in [
        None,
        Some("true"),
        Some("false"),
        Some("\"true\""),
        Some("null"),
    ] {
        for splashes in std::iter::once(None).chain(scalars.iter().map(Some)) {
            for conditional in std::iter::once(None).chain(scalars.iter().map(Some)) {
                for requires in [
                    None,
                    Some("{}"),
                    Some("{\"trialMode\": true, \"platforms\": [\"p\", 1]}"),
                    Some("3"),
                ] {
                    let mut members = Vec::new();
                    if let Some(v) = can_merge {
                        members.push(format!("\"canMerge\": {v}"));
                    }
                    if let Some(v) = splashes {
                        members.push(format!("\"splashes\": {v}"));
                    }
                    let entry = match requires {
                        Some(r) => format!(
                            "{{\"requires\": {r}, \"splashes\": {}, \"zz\": 1}}",
                            splashes.unwrap_or(&"[\"s\"]")
                        ),
                        None => "{\"splashes\": [\"s\"]}".to_owned(),
                    };
                    match conditional {
                        Some(v) if *v == "[]" => {
                            members.push(format!("\"conditional\": [{entry}]"));
                        }
                        Some(v) => members.push(format!("\"conditional\": {v}")),
                        None => {}
                    }
                    let text = format!("{{{}}}", members.join(", "));
                    let first = parse(&text);
                    let written = first.to_json().unwrap();
                    // As authored: no generated document is rewritten.
                    assert_eq!(json(&written), json(&text), "{text}");
                    let second = parse(&written);
                    assert_eq!(first.value(), second.value(), "{text}");
                    assert_eq!(
                        located(first.diagnostics()),
                        located(second.diagnostics()),
                        "{text}"
                    );
                    assert_eq!(second.to_json().unwrap(), written, "{text}");
                    for trial in [false, true] {
                        let client = SplashClient {
                            trial,
                            platforms: vec!["p".to_owned()],
                            ..SplashClient::default()
                        };
                        let (mut a, mut b) = (vec!["low".to_owned()], vec!["low".to_owned()]);
                        first.apply(&mut a, &client);
                        second.apply(&mut b, &client);
                        assert_eq!(a, b, "{text}");
                    }
                    count += 1;
                }
            }
        }
    }
    assert!(count >= 2000, "{count} documents");
}
