//! The 1.18 step retypes a legacy `repair_items` list. An entry it cannot convert is told at
//! the entry; a `repair_amount` beyond a float is the largest finite float, told at the
//! number. (The whole list was once dropped without a finding.)

use bedrock_addon_core::diagnostic::Severity;

use crate::item::common::*;

/// The path of the list.
const LIST: &str = "minecraft:item/components/minecraft:repairable/repair_items";

/// A repairable whose list holds `entry`, then a plain entry of planks.
fn repairable(entry: &str) -> String {
    format!(
        r#""minecraft:repairable": {{"repair_items": [{entry}, {{"items": ["minecraft:planks"], "repair_amount": 2}}]}}"#
    )
}

/// A `repair_amount` beyond a float is clamped to the largest finite float with the step's
/// note at the number, an information, and the entry is kept with the others.
#[test]
fn a_repair_amount_beyond_a_float_is_clamped_and_told() {
    let cx = allowlisted();
    for version in ["1.16.100", "1.17.0"] {
        for entry in [
            r#"{"items": ["minecraft:stick"], "repair_amount": 1e39}"#,
            r#"{"items": ["minecraft:stick"], "repair_amount": -1e39}"#,
        ] {
            let document = loads(&item(version, "demo:x", &repairable(entry)), &cx);
            let told: Vec<(String, Severity)> =
                with_code(document.diagnostics(), "core/invalid_value")
                    .iter()
                    .map(|d| (d.location.json_path.to_string(), d.severity))
                    .collect();
            assert_eq!(
                told,
                [(format!("{LIST}/0/repair_amount"), Severity::Info)],
                "{version} {entry}"
            );
            let text = bedrock_addon_core::document::Content::to_json(&*document).unwrap();
            assert!(
                text.contains("minecraft:planks"),
                "{version} {entry}: {text}"
            );
            assert!(
                text.contains("minecraft:stick"),
                "{version} {entry}: {text}"
            );
            assert!(text.contains("3.4028235e38"), "{version} {entry}: {text}");
        }
    }
}

/// An entry the 1.19.83 slice cannot read (a number, an object without `items`, `items` of
/// another shape): `items` is required (0x80), a value of another type 0x8; both refuse the
/// item, at the entry.
#[test]
fn a_repair_entry_the_slice_cannot_read_refuses_the_item_at_the_entry() {
    let cx = allowlisted();
    for version in ["1.16.100", "1.17.0"] {
        for entry in [
            r#"{"items": 7, "repair_amount": 1}"#,
            r#"{"repair_amount": 1}"#,
            "7",
            r#"{"a": 1}"#,
        ] {
            let d = rejects(&item(version, "demo:x", &repairable(entry)), &cx);
            assert!(
                error_at(&d, "core/invalid_value", &format!("{LIST}/0")),
                "{version} {entry}: {d:#?}"
            );
        }
    }
}

/// A list that is no array fails the slice's read too (0x8): the item is refused.
#[test]
fn a_repair_list_that_is_no_array_refuses_the_item() {
    let cx = allowlisted();
    for version in ["1.16.100", "1.17.0"] {
        let components =
            r#""minecraft:repairable": {"repair_items": {"items": ["minecraft:stick"]}}"#;
        let d = rejects(&item(version, "demo:x", components), &cx);
        assert!(
            error_at(&d, "core/invalid_value", LIST),
            "{version}: {d:#?}"
        );
    }
}

/// A repair entry that an item step retypes keeps the sign of a negative zero.
#[test]
fn a_negative_zero_in_an_item_member_a_step_retypes_keeps_its_sign() {
    let cx = third_party();
    let document = loads(
        &item(
            "1.20.50",
            "demo:x",
            r#""minecraft:max_stack_size":1,"minecraft:repairable":{"repair_items":[{"items":["minecraft:stick"],"repair_amount":-0.0}]}"#,
        ),
        &cx,
    );
    let written = document.to_json().expect("written");
    loads(&written, &cx);
    assert!(written.contains(r#""repair_amount": -0.0"#), "{written}");
}

/// Behind entries of a legacy `repair_items` list that the upgrade cannot read the game refuses
/// the item for each (its " Error Parsing Item"), so the entries are not left out of a loaded
/// item, and the index each refusal is told at is still the file's.
#[test]
fn each_repair_entry_the_upgrade_cannot_read_refuses_the_item_at_its_index_in_the_file() {
    let file = r#"{"format_version": "1.16.100", "minecraft:item": {"description": {"identifier": "demo:wand"},
        "components": {"minecraft:durability": {"max_durability": 10}, "minecraft:max_stack_size": 1,
        "minecraft:repairable": {"repair_items": [
            7,
            {"items": ["minecraft:stick", "demo:none_a"], "repair_amount": 1},
            {"repair_amount": 1},
            {"items": ["demo:none_b"], "repair_amount": 1}]}}}}"#;
    // A pack the game reads an item below 1.20.0 of.
    let d = rejects(file, &allowlisted());
    let told: Vec<(&str, Severity, String)> = d
        .iter()
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        told,
        [
            ("core/invalid_value", Severity::Error, format!("{LIST}/0")),
            ("core/invalid_value", Severity::Error, format!("{LIST}/2")),
        ]
    );
}

/// A member a legacy repair entry does not know is told at the member as the 1.19.83 slice
/// tells it, which reads the entry through the same schema; the entry is kept.
#[test]
fn an_unknown_member_of_a_legacy_repair_entry_is_told_as_the_slice_that_reads_it_tells_it() {
    let cx = allowlisted();
    let entry = r#"{"items": ["minecraft:stick"], "repair_amount": 1, "zz": 3}"#;
    let at = format!("{LIST}/0/zz");
    let told_at = |version: &str| -> Vec<(String, Severity)> {
        let document = loads(&item(version, "demo:x", &repairable(entry)), &cx);
        let text = bedrock_addon_core::document::Content::to_json(&*document).unwrap();
        assert!(text.contains("minecraft:stick"), "{version}: {text}");
        document
            .diagnostics()
            .iter()
            .filter(|d| d.location.json_path.to_string() == at)
            .map(|d| (d.code.id().to_owned(), d.severity))
            .collect()
    };
    let slice = told_at("1.19.83");
    assert!(!slice.is_empty(), "the 1.19.83 slice tells nothing at {at}");
    for version in ["1.16.100", "1.17.0"] {
        assert_eq!(told_at(version), slice, "{version}");
    }
}
