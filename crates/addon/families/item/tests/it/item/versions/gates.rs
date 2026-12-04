//! The version gates of an item: the item-level gate, the format version each component needs,
//! the legacy creator components, the custom components, and the resource-pack items.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_core::document::{ComponentRef, Content};
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_family_item::ItemFormat;

use crate::item::common::*;

/// A third-party item below 1.20.0 is refused by the item-level gate, whatever component it
/// holds; an allowlisted pack's item is not.
#[test]
fn a_third_party_item_below_1_20_0_is_refused_by_the_item_level_gate() {
    for components in [
        r#""minecraft:max_stack_size": 16"#,
        r#""minecraft:glint": true"#,
    ] {
        for version in ["1.16.100", "1.17.0", "1.19.80"] {
            let d = rejects(&item(version, "demo:x", components), &third_party());
            let told = finding(
                &d,
                "core/toggle_use_format_version",
                "",
                "To use item 'demo:x', use json format version 1.20.0 or higher",
            );
            assert_eq!(told.severity, Severity::Error, "{version} {components}");
        }
        loads(&item("1.16.100", "minecraft:x", components), &allowlisted());
    }
    loads(
        &item("1.20.0", "demo:x", r#""minecraft:max_stack_size": 16"#),
        &third_party(),
    );
}

/// An old third-party item fails on the item-level gate first: the component's own gate says
/// nothing.
#[test]
fn the_item_level_gate_comes_before_the_gate_of_a_component() {
    let weapon = r#""minecraft:weapon": {}"#;
    let d = rejects(&item("1.16.100", "demo:x", weapon), &third_party());
    finding(
        &d,
        "core/toggle_use_format_version",
        "",
        "To use item 'demo:x', use json format version 1.20.0 or higher",
    );
    assert!(
        d.iter()
            .all(|f| f.location.json_path.to_string()
                != "minecraft:item/components/minecraft:weapon"),
        "{d:#?}"
    );
    assert!(!has_text(&d, "item component"));
}

#[test]
fn a_component_below_the_version_it_was_released_at_refuses_a_third_party_item() {
    let food = r#""minecraft:food": {"nutrition": 1}"#;
    let d = rejects(&item("1.20.20", "demo:x", food), &third_party());
    finding(
        &d,
        "core/toggle_use_format_version",
        "minecraft:item/components/minecraft:food",
        "To use item component 'minecraft:food', use json format version 1.20.30 or higher",
    );
    loads(&item("1.20.20", "minecraft:x", food), &allowlisted());
}

#[test]
fn a_legacy_creator_component_refuses_a_third_party_item_with_our_text() {
    let d = rejects(
        &item(
            "1.20.0",
            "demo:x",
            r#""minecraft:chargeable": {"movement_modifier": 0.5}"#,
        ),
        &third_party(),
    );
    finding(
        &d,
        "item/legacy_only",
        "minecraft:item/components/minecraft:chargeable",
        "Item component 'minecraft:chargeable' is only available to legacy vanilla packs",
    );
}

/// 1.21.90: the list is deprecated by cereal's 0x200, an error in both masks: the item is
/// refused.
#[test]
fn the_custom_component_list_is_refused_as_deprecated_at_1_21_90() {
    let list = r#""minecraft:custom_components": ["demo:shake"]"#;
    let at_90 = rejects(&item("1.21.90", "demo:x", list), &third_party());
    let told = finding(
        &at_90,
        "core/member_deprecated",
        "minecraft:item/components/minecraft:custom_components",
        "member \"minecraft:custom_components\" is deprecated",
    );
    assert_eq!((told.severity, told.kept), (Severity::Error, false));
}

/// 1.20.80 without the Beta APIs: the toggle text, not loaded; with them it loads.
#[test]
fn the_custom_component_list_needs_the_beta_apis_at_1_20_80() {
    let list = r#""minecraft:custom_components": ["demo:shake"]"#;
    let d = rejects(&item("1.20.80", "demo:x", list), &third_party());
    assert!(has(&d, |c| c.is(&codes::TURN_ON_TOGGLE_BEFORE)));
    let mut beta = third_party();
    beta.beta_apis = true;
    loads(&item("1.20.80", "demo:x", list), &beta);
}

/// A keyed custom component is an unknown component before 1.21.90 and a custom one from it.
#[test]
fn keyed_custom_components_are_read_from_1_21_90() {
    let keyed = r#""demo:shake": {"strength": 2}, "minecraft:max_stack_size": 1"#;
    let early = loads(&item("1.21.80", "demo:x", keyed), &third_party());
    assert_eq!(
        with_code(early.diagnostics(), "core/unrecognized_component").len(),
        1
    );
    assert!(
        !early
            .components
            .iter()
            .any(|e| matches!(e, ComponentRef::Custom(_)))
    );
    let on_time = loads(&item("1.21.90", "demo:x", keyed), &third_party());
    assert!(
        on_time
            .components
            .iter()
            .any(|e| matches!(e, ComponentRef::Custom(c) if c.name == "demo:shake"))
    );
}

#[test]
fn a_resource_pack_item_from_1_16_100_is_refused() {
    let mut rp = third_party();
    rp.pack_type = PackType::Resource;
    let d = rejects(
        &item("1.16.100", "demo:x", r#""minecraft:max_stack_size": 16"#),
        &rp,
    );
    finding(
        &d,
        "item/item_in_resource_pack",
        "",
        "Item 'demo:x' with format_version 1.16.100 or greater cannot be loaded from resource packs.",
    );
}

/// A resource-pack `items/` file below 1.16.100 is parsed for validation (vanilla's client
/// loads it); the item registry is the behaviour stack's only.
#[test]
fn a_resource_pack_item_below_1_16_100_is_parsed_but_not_registered() {
    let mut rp = third_party();
    rp.pack_type = PackType::Resource;
    let document = loads(&item("1.10", "demo:x", r#""minecraft:icon": "x""#), &rp);
    assert_eq!(document.legacy.format, ItemFormat::Legacy);
    assert_eq!(
        <bedrock_addon_family_item::Item as Content>::SIDES,
        &[bedrock_addon_core::pack_identity::PackSide::Behavior]
    );
}
