//! The legacy reading of an item: the legacy item format's `components`, and the members of
//! older formats the components do not hold (`legacy`), read where their format reads them.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::ComponentRef;
use bedrock_addon_family_item::ItemFormat;
use bedrock_addon_family_item::component::{UseModifiers, Wearable};
use bedrock_addon_json::Value;

use crate::item::common::*;

#[test]
fn legacy_components_that_are_no_object_refuse_the_item() {
    let json = r#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": [1, 2]}}"#;
    let d = rejects(json, &third_party());
    let told = finding(
        &d,
        "item/components_not_object",
        "minecraft:item/components",
        "Item 'components' should be a json object",
    );
    assert_eq!(told.severity, Severity::Error);
}

#[test]
fn a_legacy_item_without_components_loads() {
    loads(
        r#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:x"}}}"#,
        &third_party(),
    );
}

/// The seed is read by the legacy item format alone: a component document holds it nowhere.
#[test]
fn a_seed_is_read_by_the_legacy_format_alone() {
    let seed = r#""minecraft:seed": {"crop_result": "wheat"}"#;
    let legacy = loads(&item("1.16.101", "demo:x", seed), &third_party());
    let format = legacy.legacy.format_item.as_ref().unwrap();
    assert_eq!(
        format.seed.as_ref().unwrap().crop_result.as_deref(),
        Some("wheat")
    );
    let components = format!(r#"{seed}, "minecraft:max_stack_size": 16"#);
    let modern = loads(&item("1.21.0", "demo:x", &components), &third_party());
    assert_eq!(modern.legacy.format, ItemFormat::DataDriven);
    assert!(
        modern.legacy.format_item.is_none(),
        "nothing reads the seed"
    );
}

/// Below 1.20.50 a `tag:` key is a tag of the `minecraft:tags` component.
#[test]
fn a_tag_key_below_1_20_50_is_a_tag() {
    let upgraded = loads(
        &item("1.20.40", "demo:x", r#""tag:demo:old": {}"#),
        &third_party(),
    );
    assert_eq!(
        upgraded
            .components
            .get::<bedrock_addon_family_item::component::Tags>()
            .unwrap()
            .tags,
        ["demo:old"]
    );
}

#[test]
fn the_mining_speed_is_read_below_1_20_30() {
    let speed = r#""minecraft:mining_speed": 1.5, "minecraft:max_stack_size": 1"#;
    let kept = loads(&item("1.20.20", "demo:x", speed), &third_party());
    assert_eq!(kept.legacy.mining_speed, Some(1.5));
}

/// An allowlisted pack's foil below 1.20.20 is the glint.
#[test]
fn an_allowlisted_pack_s_foil_below_1_20_20_is_the_glint() {
    let foil = r#""minecraft:foil": true, "minecraft:max_stack_size": 1"#;
    let allowlisted = loads(&item("1.20.10", "minecraft:x", foil), &allowlisted());
    assert_eq!(allowlisted.legacy.is_glint, Some(true));
}

/// Below 1.20.50 `use_modifiers` is no component: it is a legacy member, kept for write-back.
#[test]
fn use_modifiers_below_1_20_50_is_a_legacy_member() {
    let modifiers = loads(
        &item(
            "1.20.40",
            "demo:x",
            r#""minecraft:use_modifiers": {"use_duration": 1.0}, "minecraft:max_stack_size": 1"#,
        ),
        &third_party(),
    );
    assert!(!modifiers.components.contains::<UseModifiers>());
    assert!(
        modifiers
            .legacy
            .shared
            .contains_key("minecraft:use_modifiers")
    );
}

#[test]
fn the_interact_button_of_1_21_0_is_a_legacy_member() {
    let button = loads(
        &item("1.21.0", "demo:x", r#""minecraft:interact_button": true"#),
        &third_party(),
    );
    assert_eq!(
        button.legacy.shared.get("minecraft:interact_button"),
        Some(&Value::from(true))
    );
}

#[test]
fn a_wearable_s_protection_below_1_20_20_is_read() {
    let worn = loads(
        &item(
            "1.20.10",
            "minecraft:x",
            r#""minecraft:wearable": {"slot": "slot.armor.head", "protection": 3}"#,
        ),
        &allowlisted(),
    );
    assert_eq!(worn.components.get::<Wearable>().unwrap().protection, 3);
    assert!(
        above_info(worn.diagnostics()).is_empty(),
        "{:#?}",
        worn.diagnostics()
    );
}

#[test]
fn a_render_offsets_string_of_1_20_0_is_read() {
    let offsets = loads(
        &item(
            "1.20.0",
            "minecraft:x",
            r#""minecraft:render_offsets": "tools""#,
        ),
        &allowlisted(),
    );
    assert!(
        !offsets
            .components
            .iter()
            .any(|e| matches!(e, ComponentRef::Unknown { .. }))
    );
    assert!(
        offsets
            .diagnostics()
            .iter()
            .all(|f| f.severity < Severity::Error)
    );
}
