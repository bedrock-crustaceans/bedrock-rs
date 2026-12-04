//! Writing a side file back: round trips (the JSON as written, read back equal and rewritten
//! identically), the members kept beside the typed fields, and what a write gives for a value
//! built by hand.

use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_family_texture_ui_info::{Nineslice, SliceSize, TextureUiInfo};

use super::common::{REJECTED_SHEETS, SHEET, fixture, json, parse, read_at};

/// Reads `text`, writes it, and requires the written text to read back equal and to rewrite
/// identically; returns the document and the written text.
fn round_trip<T: Content + PartialEq + std::fmt::Debug>(
    path: &str,
    text: &str,
) -> (Document<T>, String) {
    let document = read_at::<T>(path, text).unwrap_or_else(|e| panic!("{path}: {e}"));
    let written = document.to_json().expect("it writes");
    let again = read_at::<T>(path, &written).unwrap_or_else(|e| panic!("{path} rewritten: {e}"));
    assert_eq!(again.value(), document.value(), "{path}: read back");
    assert_eq!(again.to_json().unwrap(), written, "{path}: rewritten");
    assert!(again.diagnostics().is_empty() || !document.diagnostics().is_empty());
    (document, written)
}

/// A vanilla side file.
fn vanilla(name: &str) -> String {
    fixture(&format!("vanilla/{name}"))
}

/// `text` as the writer lays JSON out: what a write-back that changes nothing gives.
fn json_text(text: &str) -> String {
    bedrock_addon_json::to_text(&json(text)).unwrap()
}

#[test]
fn a_vanilla_nine_slice_file_round_trips() {
    let text = vanilla("book_pageedge_left.json");
    let (info, written) = round_trip::<TextureUiInfo>("textures/ui/book_pageedge_left.json", &text);
    assert!(info.diagnostics().is_empty());
    assert_eq!(json(&written), json(&text));
}

#[test]
fn a_vanilla_aseprite_sheet_round_trips() {
    let text = vanilla("jump-mouse.json");
    let (info, written) = round_trip::<TextureUiInfo>("textures/ui/jump-mouse.json", &text);
    assert!(info.diagnostics().is_empty());
    assert_eq!(json(&written), json(&text));
}

#[test]
fn a_nine_slice_member_the_typed_field_cannot_say_is_written_back_as_written() {
    let slice = |text: &str| {
        let (info, written) = round_trip::<TextureUiInfo>("textures/ui/x.json", text);
        assert_eq!(written, json_text(text), "{text}");
        let TextureUiInfo::Nineslice(nineslice) = info.into_value() else {
            panic!("a nine-slice file")
        };
        nineslice
    };
    // a number written with a fraction part stays that number
    assert_eq!(
        slice(r#"{ "nineslice_size": 4.0 }"#).nineslice_size,
        Some(SliceSize::All(4.0))
    );
    // elements the game does not read, or reads as 0 or 1, stay
    assert_eq!(
        slice(r#"{ "base_size": [3, 5, 9] }"#).base_size,
        Some([3.0, 5.0])
    );
    assert_eq!(
        slice(r#"{ "nineslice_size": ["a", true, null, 2] }"#).nineslice_size,
        Some(SliceSize::Sides([0.0, 1.0, 0.0, 2.0]))
    );
    assert_eq!(
        slice(r#"{ "nineslice_size": true }"#).nineslice_size,
        Some(SliceSize::All(1.0))
    );
    // a null member is no value and stays a member
    let nulls =
        slice(r#"{ "nineslice_size": null, "base_size": null, "tiled": null, "other": null }"#);
    assert_eq!(
        (nulls.nineslice_size, nulls.base_size, nulls.tiled),
        (None, None, None)
    );
    // what the typed fields say exactly needs no copy beside them
    let exact =
        slice(r#"{ "nineslice_size": [1, 2, 3, 4], "base_size": [16, 2.5], "tiled": false }"#);
    assert!(exact.extra.is_empty());
    assert!(slice(r#"{ "nineslice_size": 0.5 }"#).extra.is_empty());
}

#[test]
fn a_sheet_number_written_with_a_fraction_part_is_written_as_an_integer() {
    // recorded: jsoncpp's `isInt` accepts `100.0`; the typed sheet holds integers
    let text = r#"{ "frames": [ { "frame": { "x": 0.0, "y": 0 }, "duration": 100.0 } ],
        "meta": { "image": "a.png", "size": { "w": 8.0, "h": 8 } } }"#;
    let (info, written) = round_trip::<TextureUiInfo>("textures/ui/x.json", text);
    assert!(matches!(info.value(), TextureUiInfo::Aseprite(_)));
    assert_eq!(
        json(&written),
        json(
            r#"{ "frames": [ { "frame": { "x": 0, "y": 0 }, "duration": 100 } ],
            "meta": { "image": "a.png", "size": { "w": 8, "h": 8 } } }"#
        )
    );
    assert!(written.contains("\"duration\": 100\n"), "{written}");
}

/// A nine-slice value built by hand with a negative zero is written with its sign: the writer
/// writes a whole number as an integer, and an integer zero has none.
#[test]
fn a_negative_zero_of_a_nine_slice_is_written_with_its_sign() {
    let info = TextureUiInfo::Nineslice(Nineslice {
        nineslice_size: Some(SliceSize::Sides([-0.0, 4.0, 0.0, 2.5])),
        base_size: Some([-0.0, 16.0]),
        ..Nineslice::default()
    });
    let written = info.to_json().expect("written");
    let line: String = written.split_whitespace().collect();
    assert!(
        line.contains(r#""nineslice_size":[-0.0,4,0,2.5]"#),
        "{written}"
    );
    assert!(line.contains(r#""base_size":[-0.0,16]"#), "{written}");
}

/// Fractions are written as the shortest number, whole numbers as integers, nothing invented.
#[test]
fn a_built_nine_slice_writes_fractions_shortest_and_whole_numbers_as_integers() {
    let built = TextureUiInfo::Nineslice(Nineslice {
        nineslice_size: Some(SliceSize::All(0.1)),
        base_size: Some([16.0, 2.5]),
        ..Nineslice::default()
    });
    assert_eq!(
        built.to_json().unwrap(),
        "{\n  \"nineslice_size\": 0.1,\n  \"base_size\": [\n    16,\n    2.5\n  ]\n}\n"
    );
}

#[test]
fn an_empty_nine_slice_is_written_as_an_empty_object() {
    assert_eq!(
        TextureUiInfo::Nineslice(Nineslice::default())
            .to_json()
            .unwrap(),
        "{}\n"
    );
}

/// Values the game ignores are written back as they were.
#[test]
fn values_the_game_ignores_are_written_back_as_they_were() {
    let text = r#"{ "nineslice_size": [1, 2, 3], "base_size": 4, "tiled": "yes" }"#;
    let (_, written) = round_trip::<TextureUiInfo>("textures/ui/x.json", text);
    assert_eq!(json(&written), json(text));
}

/// A sheet a test refuses is written back as it was: the empty hash export, the hash export of
/// the game's exporter and each sheet with one failing test.
#[test]
fn a_rejected_sheet_is_written_back_as_it_was() {
    let hash = [
        r#"{ "frames": {}, "meta": { "image": "a.png", "size": { "w": 1, "h": 1 } } }"#.to_owned(),
        r#"{ "frames": { "a.png": { "frame": { "x": 0, "y": 0 }, "duration": 100 } }, "meta": { "image": "x.png", "size": { "w": 16, "h": 8 } } }"#.to_owned(),
    ];
    let failing = REJECTED_SHEETS
        .iter()
        .map(|(from, to, _)| SHEET.replacen(from, to, 1));
    for text in hash.into_iter().chain(failing) {
        let doc = parse(&text);
        assert!(
            matches!(doc.value(), TextureUiInfo::RejectedAseprite(_)),
            "{text}"
        );
        assert_eq!(json(&doc.to_json().unwrap()), json(&text), "{text}");
    }
}

/// A field cleared by hand is not written, kept member or not.
#[test]
fn a_cleared_typed_field_is_not_written() {
    let info = read_at::<TextureUiInfo>(
        "textures/ui/x.json",
        r#"{ "nineslice_size": 4.0, "base_size": [3, 5, 9] }"#,
    )
    .unwrap();
    let TextureUiInfo::Nineslice(mut cleared) = info.into_value() else {
        panic!("a nine-slice file")
    };
    cleared.nineslice_size = None;
    cleared.base_size = None;
    assert_eq!(TextureUiInfo::Nineslice(cleared).to_json().unwrap(), "{}\n");
}

#[test]
fn a_changed_typed_field_is_written_instead_of_the_kept_member() {
    let info = read_at::<TextureUiInfo>(
        "textures/ui/x.json",
        r#"{ "nineslice_size": 4.0, "base_size": [3, 5, 9], "tiled": "yes" }"#,
    )
    .unwrap();
    let TextureUiInfo::Nineslice(mut nineslice) = info.into_value() else {
        panic!("a nine-slice file")
    };
    nineslice.nineslice_size = Some(SliceSize::All(2.0));
    nineslice.base_size = Some([8.0, 8.0]);
    nineslice.tiled = Some(true);
    assert_eq!(
        TextureUiInfo::Nineslice(nineslice).to_json().unwrap(),
        json_text(r#"{ "nineslice_size": 2, "base_size": [8, 8], "tiled": true }"#)
    );
}
