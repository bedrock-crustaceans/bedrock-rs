//! The side-car root keys of the payload (`__deprecated_components`,
//! `deprecated_component_data`, `legacy_data`), which a file may not write itself.

use bedrock_addon_core::diagnostic::Severity;

use crate::item::common::*;

/// An item at `version` whose payload holds the side-car `key`.
fn with_side_car(version: &str, key: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:max_stack_size": 1}}, "{key}": {{"on_use": {{"on_use_trigger": {{"event": "e"}}}}}}}}}}"#
    )
}

/// `__deprecated_components` is an unknown member of the 1.26.30 payload: an error in the
/// strict slice.
#[test]
fn a_1_26_30_item_refuses_deprecated_components_as_an_unknown_member() {
    let unknown = rejects(
        &with_side_car("1.26.30", "__deprecated_components"),
        &third_party(),
    );
    assert!(
        unknown.iter().any(|f| f.severity == Severity::Error
            && f.code.id() == "core/unrecognized_field"
            && f.location.json_path.to_string() == "minecraft:item/__deprecated_components"),
        "{unknown:#?}"
    );
}

/// Bound with `deprecateName`: cereal's 0x200, an error in both masks that rejects the item.
#[test]
fn a_1_26_30_item_refuses_the_deprecated_side_car_names() {
    for key in ["deprecated_component_data", "legacy_data"] {
        let d = rejects(&with_side_car("1.26.30", key), &third_party());
        let told = finding(
            &d,
            &format!("item/{key}_deprecated"),
            &format!("minecraft:item/{key}"),
            &format!("member \"{key}\" is deprecated"),
        );
        assert_eq!(told.severity, Severity::Error, "{key}");
    }
}

/// Bound with `deprecateName` in the 1.20.30–1.26.0 roots: cereal's 0x200 as above, the
/// reader's two flags clear for a JSON object (`expectedType` is `Object` and the loader
/// config's first byte is zero for JSON): the item is refused.
#[test]
fn a_1_26_0_item_refuses_deprecated_components_as_a_deprecated_name() {
    let older = rejects(
        &with_side_car("1.26.0", "__deprecated_components"),
        &third_party(),
    );
    let told = finding(
        &older,
        "item/deprecated_components_deprecated",
        "minecraft:item/__deprecated_components",
        "member \"__deprecated_components\" is deprecated",
    );
    assert_eq!(told.severity, Severity::Error);
}
