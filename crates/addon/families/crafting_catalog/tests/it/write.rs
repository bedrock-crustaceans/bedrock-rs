//! Writing a catalogue back: `parse(write(parse(x))) == parse(x)`, the written version, unknown
//! members put in code written at their level, nothing written the author did not write, and the
//! written text pinned in `it/written.pins` (what `to_json` writes for every
//! fixture that loads, for probes of each member and for a value built by hand).

use bedrock_addon_core::document::Content;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_crafting_catalog::CraftingCatalog;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{Indent, Value, WriteStyle};
use bedrock_addon_test_support::json::strict as json;
use bedrock_addon_test_support::written_pins::{
    assert_as_pinned, fixtures_below, parse, render, written,
};

use super::common::*;

/// Writes `catalog`, re-reads the text strictly (no comments, no finding) and requires the
/// re-read value to equal it and to write the same text again.
#[track_caller]
fn round_trip(catalog: &CraftingCatalog) -> String {
    let written = catalog.to_json().unwrap();
    json(&written);
    let again = loads(&written);
    assert!(
        !again
            .diagnostics()
            .iter()
            .any(|f| f.severity > bedrock_addon_core::diagnostic::Severity::Warning),
        "{:#?}",
        again.diagnostics()
    );
    assert_eq!(again.value(), catalog);
    assert_eq!(again.to_json().unwrap(), written, "the rewrite differs");
    written
}

/// Documents that reach each member: both item forms, an aux value, an icon, a loose group,
/// unknown members at each level, an empty list.
const PROBES: &[&str] = &[
    r#"{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {"categories": [{"category_name": "items", "groups": [{"items": ["a:b", {"name": "a:c:2"}]}]}]}}"#,
    r#"{"format_version": "1.26.50", "minecraft:crafting_items_catalog": {"categories": [{"category_name": "nature", "groups": [{"group_identifier": {"name": "a:g", "icon": {"name": "a:i"}, "odd": 1}, "items": [], "colour": "red"}], "x": [null]}], "y": {}}, "z": true}"#,
    r#"{"format_version": "1.26.50", "minecraft:crafting_items_catalog": {"categories": []}}"#,
];

#[test]
fn the_catalogue_is_written_as_pinned() {
    let mut cases: Vec<(String, String)> = Vec::new();
    // The family's fixtures, with its pack fragment of `bedrock_addon`'s determinism stack.
    for (name, text) in fixtures_below(env!("CARGO_MANIFEST_DIR"), "", ".json") {
        if parse::<CraftingCatalog>(PATH, &text).is_ok() {
            cases.push((name, written::<CraftingCatalog>(PATH, &text)));
        }
    }
    for probe in PROBES {
        cases.push(((*probe).to_owned(), written::<CraftingCatalog>(PATH, probe)));
    }
    cases.push((
        "all_categories(), built by hand".to_owned(),
        all_categories().to_json().unwrap(),
    ));
    assert_as_pinned(
        env!("CARGO_MANIFEST_DIR"),
        "it/written.pins",
        &render(&cases),
    );
}

#[test]
fn a_catalogue_of_all_four_categories_is_written_as_its_expected_document() {
    let document = loads(&fixture("all_categories.json"));
    let written = round_trip(document.value());
    assert_eq!(
        json(&written),
        json(&fixture("all_categories.expected.json"))
    );
    let again = loads(&written);
    assert_eq!(again.version().parsed_as, FormatVersion::new(1, 26, 50));
}

#[test]
fn the_written_format_version_is_the_newest_struct_s_whatever_the_file_said() {
    let text = fixture("all_categories.json").replace("1.21.60", "1.26.40");
    let written = loads(&text).to_json().unwrap();
    let root = json(&written);
    let root = root.as_object().unwrap();
    assert_eq!(root.len(), 2);
    assert_eq!(
        root.get("format_version").and_then(Value::as_str),
        Some("1.26.50")
    );
    assert!(root.get("minecraft:crafting_items_catalog").is_some());
    // `format_version` first, as vanilla's own files have it.
    assert!(
        written.trim_start().starts_with("{\n  \"format_version\""),
        "{written}"
    );
}

/// `vanilla_1.26.40`'s file: the strongest capture.
#[test]
fn vanilla_s_1_26_40_catalogue_round_trips() {
    let document = loads(&fixture("vanilla_1_26_40_line_comments.json"));
    let written = round_trip(document.value());
    // The same members as the capture, comments apart, under the newest struct's version.
    let stripped: String = fixture("vanilla_1_26_40_line_comments.json")
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
        .replace("\"1.26.40\"", "\"1.26.50\"");
    assert_eq!(json(&written), json(&stripped));
}

/// The decoded twin of vanilla's MCB-encoded 1.26.50 catalogue
/// (`behavior_packs/vanilla_1.26.50/item_catalog/crafting_item_catalog.json` of 1.26.60, header
/// `7f 4d 43 42 01 00 1a 00 32 00`; a scratch decode with the bind order), the strict slice's
/// oracle. The storage crate's catalogue body decoder reads the original to the same document.
fn decoded() -> String {
    fixture("vanilla_1_26_50/crafting_item_catalog.decoded.json")
}

#[test]
fn vanilla_s_1_26_50_catalogue_round_trips_at_its_version() {
    let document = loads(&decoded());
    let written = document.to_json().unwrap();
    assert!(written.contains(r#""format_version": "1.26.50""#));
    let again = loads(&written);
    assert_eq!(again.value(), document.value());
    assert_eq!(
        again.to_json().unwrap(),
        written,
        "the second write differs"
    );
}

/// What is built by hand is written as a file that loads back to it.
#[test]
fn a_hand_built_catalogue_is_written_as_a_file_that_loads_it() {
    let built = all_categories();
    let written = built.to_json().unwrap();
    assert_eq!(loads(&written).value(), &built);
}

/// A catalogue read with unknown members below 1.26.50 holds none: the writer stamps 1.26.50
/// and the written file reads back to the same value without a finding.
#[test]
fn a_catalogue_read_with_unknown_members_is_written_without_them() {
    let document = loads(&with_unknown_members("1.21.60"));
    let written = document.to_json().unwrap();
    assert!(
        written.contains(r#""format_version": "1.26.50""#),
        "{written}"
    );
    let again = loads(&written);
    assert!(again.diagnostics().is_empty(), "{:#?}", again.diagnostics());
    assert_eq!(again.value(), document.value());
}

/// A read keeps no unknown member; one put in the document's table in code is written after
/// the known members of its level, at 1.26.50, where the strict slice refuses it.
#[test]
fn a_hand_built_extra_is_written_after_the_known_members_and_refused_on_read() {
    let mut document = loads(&fixture("all_categories.json"));
    let root = JsonPath::of_keys(["minecraft:crafting_items_catalog"]);
    document.unknown_mut().put(&root, "note", json("[1, 2]"));
    document
        .unknown_mut()
        .put(&root.child("categories").index(0), "hidden", json("true"));
    let written = document.to_json().unwrap();
    assert!(
        written.contains("\"format_version\": \"1.26.50\""),
        "{written}"
    );
    let position = |needle: &str| written.find(needle).unwrap_or_else(|| panic!("{needle}"));
    assert!(position("\"categories\"") < position("\"note\""));
    assert!(position("\"groups\"") < position("\"hidden\""));
    let found = rejects(&written);
    let unknown: Vec<String> = found
        .iter()
        .filter(|f| f.code.id() == "core/unrecognized_field")
        .map(|f| {
            assert_eq!(f.severity, bedrock_addon_core::diagnostic::Severity::Error);
            f.location.json_path.to_string()
        })
        .collect();
    assert_eq!(
        unknown,
        [
            "minecraft:crafting_items_catalog/note",
            "minecraft:crafting_items_catalog/categories/0/hidden"
        ]
    );
}

#[test]
fn an_object_item_without_unknown_members_is_written_as_the_string() {
    let text = r#"{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {"categories": [
        {"category_name": "items", "groups": [{"items": [{"name": "custom:a:3"}]}]}]}}"#;
    let written = round_trip(loads(text).value());
    assert!(written.contains("\"custom:a:3\""));
    assert!(!written.contains("\"name\""), "{written}");
}

#[test]
fn nothing_the_author_did_not_write_is_written() {
    let text = fixture("empty_arrays/groups_and_items.json");
    let written = round_trip(loads(&text).value());
    assert_eq!(json(&written), json(&text.replace("1.21.60", "1.26.50")));
    assert!(!written.contains("group_identifier"));
    let named = r#"{"format_version": "1.26.50", "minecraft:crafting_items_catalog": {"categories": [
        {"category_name": "nature", "groups": [{"group_identifier": {"name": "custom:g"}, "items": []}]}]}}"#;
    let written = round_trip(loads(named).value());
    assert_eq!(json(&written), json(named));
    assert!(!written.contains("icon"));
}

#[test]
fn write_json_honours_the_style() {
    let document = loads(&fixture("empty_arrays/categories.json"));
    let mut compact = Vec::new();
    document
        .write_json(
            &mut compact,
            WriteStyle {
                indent: Indent::Compact,
                trailing_newline: false,
            },
        )
        .unwrap();
    assert_eq!(
        String::from_utf8(compact).unwrap(),
        r#"{"format_version":"1.26.50","minecraft:crafting_items_catalog":{"categories":[]}}"#
    );
}
