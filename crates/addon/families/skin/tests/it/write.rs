//! Writing `skins.json` back: a document is written as it was authored, and an edit of the
//! typed value is written as the fields say. The written text of each probe is pinned in
//! `write.pins` (`bedrock_addon_test_support::written_pins`).

use bedrock_addon_core::document::Content;
use bedrock_addon_family_skin::SkinPack;
use bedrock_addon_test_support::written_pins::{assert_as_pinned, edited, render, written};

use crate::common::{DOCS, json, pack, parse, skin};

const PATH: &str = "skins.json";

#[test]
fn the_documentation_s_example_pack_is_written_back_as_read() {
    assert_eq!(json(&parse(DOCS).to_json().unwrap()), json(DOCS));
}

#[test]
fn an_empty_skin_pack_is_written_as_an_empty_object() {
    assert_eq!(SkinPack::default().to_json().unwrap().trim(), "{}");
}

#[test]
fn the_optional_members_are_written_back_as_written() {
    let members = r#", "animations": { "move.arms": "animation.x" }, "enable_attachables": false, "hide_armor": "yes", "held_item_ignores_lighting": [1], "tag": 7"#;
    let text = pack(&skin(members));
    assert_eq!(json(&parse(&text).to_json().unwrap()), json(&text));
}

#[test]
fn nothing_is_invented_for_the_members_a_skin_lacks() {
    let text = pack(&skin(""));
    assert_eq!(json(&parse(&text).to_json().unwrap()), json(&text));
}

#[test]
fn a_path_too_long_for_the_game_s_buffer_is_written_back_as_it_was() {
    for length in [1023, 1024] {
        let long = "p".repeat(length);
        let text = pack(&skin(&format!(r#", "cape": "{long}""#)).replace("a.png", &long));
        assert_eq!(
            json(&parse(&text).to_json().unwrap()),
            json(&text),
            "{length}"
        );
    }
}

#[test]
fn string_members_of_another_type_are_written_back_as_written() {
    let text = r#"{ "serialize_name": "p", "localization_name": true, "extra": 1, "skins": [{ "localization_name": false, "geometry": 3, "texture": null, "cape": true, "type": [] }] }"#;
    assert_eq!(json(&parse(text).to_json().unwrap()), json(text));
}

/// A root that is no object is refused, so there is nothing to write for it.
#[test]
fn skin_lists_are_written_as_authored() {
    for text in [
        "{}",
        r#"{"skins":[{"localization_name":"a","texture":"a.png"}]}"#,
        r#"{"serialize_name":5,"localization_name":true,"skins":[{"localization_name":true,"geometry":5,"texture":["x"],"type":null,"cape":{}}, "x", 4]}"#,
        r#"{"skins":{"b":{"texture":"b.png"},"a":{"texture":"a.png"}}}"#,
        r#"{"skins":5}"#,
        r#"{"skins":[]}"#,
    ] {
        let written = parse(text).to_json().unwrap();
        assert_eq!(json(&written), json(text), "wrote {written}");
    }
}

#[test]
fn a_written_skin_list_is_written_again_unchanged() {
    for text in [
        r#"{"skins":[{"localization_name":"a","texture":"a.png"}]}"#,
        r#"{"skins":{"b":{"texture":"b.png"},"a":{"texture":"a.png"}}}"#,
        r#"{"skins":5}"#,
    ] {
        let written = parse(text).to_json().unwrap();
        assert_eq!(parse(&written).to_json().unwrap(), written, "{text}");
    }
}

#[test]
fn an_edited_skin_pack_writes_itself_from_its_fields() {
    let mut pack = parse(r#"{"skins":[{"texture":"a.png"}, 4]}"#).into_value();
    assert!(pack.written.is_some());
    pack.localization_name = Some("p".to_owned());
    assert_eq!(
        json(&pack.to_json().unwrap()),
        json(r#"{"localization_name":"p","skins":[{"texture":"a.png"}]}"#)
    );
}

#[test]
fn a_skin_pack_the_fields_say_whole_keeps_nothing_written() {
    assert_eq!(*parse(r#"{"skins":[{"texture":"a.png"}]}"#).written, None);
}

#[test]
fn generated_skin_lists_round_trip() {
    let values = [
        "\"s\"",
        "\"\"",
        "\"free\"",
        "3",
        "true",
        "null",
        "[]",
        "{}",
        "{\"k\": 1}",
        "[\"a\"]",
    ];
    let members = [
        "localization_name",
        "geometry",
        "texture",
        "type",
        "cape",
        "animations",
        "hide_armor",
        "other",
    ];
    let mut count = 0;
    for member in members {
        for value in values {
            for pack_name in values {
                for skins in [
                    "[{entry}]",
                    "{\"k\": {entry}}",
                    "[{entry}, 4, {entry}]",
                    "7",
                ] {
                    let entry = format!(r#"{{ "{member}": {value}, "texture": "t.png" }}"#);
                    let text = format!(
                        r#"{{ "localization_name": {pack_name}, "serialize_name": {value}, "skins": {} }}"#,
                        skins.replace("{entry}", &entry)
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
    assert!(count >= 3000, "{count} documents");
}

const PROBES: &[&str] = &[
    r#"{"serialize_name": "p", "localization_name": "p", "skins": [{"localization_name": "a", "geometry": "geometry.humanoid.custom", "texture": "a.png", "type": "free", "cape": "c.png", "animations": {"move.arms": "animation.x"}, "enable_attachables": false, "held_item_ignores_lighting": [1], "hide_armor": "yes", "tag": 7}]}"#,
    r#"{"serialize_name": 5, "localization_name": true, "extra": 1, "skins": [{"localization_name": false, "geometry": 3, "texture": null, "cape": true, "type": []}]}"#,
    r#"{"skins": [{"localization_name": "a", "texture": "a.png"}, "x", 4]}"#,
    r#"{"skins": {"b": {"texture": "b.png"}, "a": {"texture": "a.png"}}}"#,
    r#"{"skins": [{"texture": "a.png", "hide_armor": null, "animations": null}], "odd": [null]}"#,
    r#"{"skins": 5}"#,
    r#"{"skins": []}"#,
    "{}",
];

#[test]
fn the_skin_pack_is_written_as_pinned() {
    let mut cases: Vec<(String, String)> = Vec::new();
    for probe in PROBES {
        cases.push(((*probe).to_owned(), written::<SkinPack>(PATH, probe)));
    }
    for probe in PROBES {
        cases.push((
            format!("{probe}, localization_name set to \"edited\""),
            edited::<SkinPack>(PATH, probe, |pack| {
                pack.localization_name = Some("edited".to_owned());
            }),
        ));
    }
    assert_as_pinned(env!("CARGO_MANIFEST_DIR"), "it/write.pins", &render(&cases));
}
