//! Which struct a `format_version` selects: the legacy item format, the component documents
//! and the versions as written.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_item::history::ItemHistory;
use bedrock_addon_family_item::{Item, ItemFormat};
use bedrock_addon_json::Value;

use crate::item::common::*;

/// The struct a document is parsed by, as written.
fn written_as(json: &str, cx: &bedrock_addon_core::load::LoadContext) -> ItemHistory {
    match Item::parse_as_written(&PackPath::from_static("items/x.json"), json.as_bytes(), cx) {
        Ok(document) => document.into_value(),
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

#[test]
fn versions_after_1_16_100_and_before_1_17_0_are_the_legacy_format() {
    for version in ["1.16.99", "1.16.101", "1.16.999"] {
        let json = item(version, "minecraft:x", "");
        assert!(
            matches!(written_as(&json, &allowlisted()), ItemHistory::V1_10_0(_)),
            "{version}"
        );
    }
}

/// 1.16.101 is not fixed by the 1.18 fixers: the name stays as written.
#[test]
fn a_legacy_format_item_after_1_16_100_keeps_the_names_the_1_18_fixers_rename() {
    let json = item(
        "1.16.101",
        "minecraft:x",
        r#""minecraft:food": {"nutrition": 1, "saturation_modifier": "good"}"#,
    );
    let ItemHistory::V1_10_0(legacy) = written_as(&json, &allowlisted()) else {
        panic!("not the legacy format");
    };
    let food = legacy.components.food.unwrap();
    assert_eq!(food.saturation_modifier, Some(Value::from("good")));
}

#[test]
fn component_documents_route_by_version_and_components() {
    let stack = r#""minecraft:max_stack_size": 16"#;
    for version in ["1.16.100", "1.17.0"] {
        let json = item(version, "minecraft:x", stack);
        assert!(
            matches!(written_as(&json, &allowlisted()), ItemHistory::V1_16_100(_)),
            "{version}"
        );
    }
    for components in ["", r#""minecraft:foil": true"#] {
        let json = item("1.21.0", "demo:x", components);
        assert!(
            matches!(written_as(&json, &third_party()), ItemHistory::V1_10_0(_)),
            "1.21.0 with {components:?}"
        );
    }
    let json = item("1.21.0", "demo:x", r#""tag:demo:x": {}"#);
    assert!(matches!(
        written_as(&json, &third_party()),
        ItemHistory::V1_20_80(_)
    ));
}

/// The modern documents bind `components` required with
/// `ComponentStorageConstraint::minSize(1)` (1.26.30, 1.26.50, beta). A stable document without
/// a registered component is routed to the legacy item format before the binding is reached.
#[test]
fn a_stable_item_without_a_component_is_routed_to_the_legacy_format() {
    for version in ["1.26.30", "1.26.50"] {
        let document = loads(&item(version, "demo:x", ""), &third_party());
        assert_eq!(document.legacy.format, ItemFormat::Legacy, "{version}");
    }
}

/// A JSON item without `format_version` is refused.
/// `parseDocument` finds no version (`fromString("")` gives none), logs "document's version not
/// found or not readable", and `upgradeJson` adds "Item is an invalid json object."; the item
/// is not loaded. (Was the legacy item format at 0.0.0 with a warning.)
#[test]
fn a_json_item_without_a_version_is_refused() {
    let json = r#"{"minecraft:item": {"description": {"identifier": "demo:x"}, "components": {"minecraft:max_stack_size": 16}}}"#;
    let d = rejects(json, &third_party());
    let errors: Vec<String> = d
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.code.to_string())
        .collect();
    assert_eq!(
        errors,
        [
            "document's version not found or not readable",
            "Item is an invalid json object."
        ],
        "{d:#?}"
    );
    assert!(has(&d, |c| matches!(c.id(), "core/version_not_readable")));
}

#[test]
fn two_part_versions_are_read_as_x_y_0() {
    for (written, expected) in [
        ("1.10", FormatVersion::new(1, 10, 0)),
        ("1.16", FormatVersion::new(1, 16, 0)),
    ] {
        let document = loads(&item(written, "demo:x", ""), &third_party());
        assert_eq!(document.version().written, Some(expected), "{written}");
    }
}

/// An unparsable string is rejected; the core envelope reads it as a "Malformed format
/// version", where the fixture names `UnsupportedVersion`.
#[test]
fn an_unparsable_version_string_is_refused() {
    let d = rejects(&item("one.two", "demo:x", ""), &third_party());
    assert!(
        has(&d, |c| matches!(c.id(), "item/version_not_readable")),
        "{d:#?}"
    );
}
