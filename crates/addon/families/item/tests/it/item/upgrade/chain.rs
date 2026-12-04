//! An older item through the whole chain to the newest format: what the load of a document
//! of each format gives.

use bedrock_addon_core::document::{ComponentRef, CustomComponent};
use bedrock_addon_family_item::component::{
    StartUsing, StorageItem, StorageWeightLimit, StorageWeightModifier, UseModifiers,
};
use bedrock_addon_family_item::{Item, ItemFormat};

use super::super::common::*;

/// The item of 1.16.100 through every step loaded, and the item its after file loads as, both without
/// the legacy reading the JSON of each side gives.
fn full_chain() -> (bedrock_addon_core::document::Document<Item>, Item) {
    let document = loads(
        &item_fixture("upgrade/1_16_100_through_every_step.before.json"),
        &allowlisted(),
    );
    let mut expected = loads(
        &item_fixture("upgrade/1_16_100_through_every_step.after.json"),
        &allowlisted(),
    )
    .into_value();
    expected.legacy.shared.clear();
    (document, expected)
}

#[test]
fn a_1_16_100_item_is_marked_upgraded() {
    let (document, _) = full_chain();
    assert!(document.version().upgraded);
}

#[test]
fn a_1_16_100_item_through_every_step_is_the_newest_item_of_its_after_file() {
    let (document, mut expected) = full_chain();
    let mut got = document.value().clone();
    got.legacy.shared.clear();
    got.deprecated = bedrock_addon_family_item::ItemDeprecatedData::default();
    got.legacy.category = None;
    expected.legacy.category = None;
    assert_eq!(got, expected);
}

#[test]
fn a_1_16_100_item_keeps_its_on_consume_in_the_side_car() {
    let (document, _) = full_chain();
    assert_eq!(
        document
            .deprecated
            .on_consume
            .as_ref()
            .unwrap()
            .event
            .as_deref(),
        Some("demo:ate")
    );
}

#[test]
fn a_1_16_100_item_keeps_its_format_and_category_in_the_legacy_reading() {
    let (document, _) = full_chain();
    assert_eq!(document.legacy.format, ItemFormat::DataDriven);
    assert_eq!(document.legacy.category.as_deref(), Some("equipment"));
}

#[test]
fn a_1_21_50_storage_item_gets_its_weight_components_at_their_defaults() {
    let json = item(
        "1.21.50",
        "demo:x",
        r#""minecraft:max_stack_size": 1, "minecraft:storage_item": {}"#,
    );
    let latest = loads(&json, &third_party());
    assert_eq!(
        latest
            .components
            .get::<StorageWeightLimit>()
            .unwrap()
            .max_weight_limit,
        64
    );
    assert_eq!(
        latest
            .components
            .get::<StorageWeightModifier>()
            .unwrap()
            .weight_in_storage_item,
        4
    );
    assert!(latest.components.contains::<StorageItem>());
}

#[test]
fn a_1_26_30_use_modifiers_starts_if_first() {
    let json = item(
        "1.26.30",
        "demo:x",
        r#""minecraft:use_modifiers": {"use_duration": 1.0}"#,
    );
    assert_eq!(
        loads(&json, &third_party())
            .components
            .get::<UseModifiers>()
            .unwrap()
            .start_using,
        StartUsing::IfFirst
    );
}

#[test]
fn a_1_26_0_digger_without_triggers_has_no_side_car_entry() {
    let json = item(
        "1.26.0",
        "demo:x",
        r#""minecraft:digger": {"destroy_speeds": [{"block": "minecraft:dirt", "speed": 2}]}"#,
    );
    assert!(
        loads(&json, &third_party())
            .deprecated
            .legacy_on_dig
            .is_none()
    );
}

/// A 1.21.80 item of the custom component list, read with the Beta APIs.
fn listed_custom_components() -> bedrock_addon_core::document::Document<Item> {
    let json = item(
        "1.21.80",
        "demo:x",
        r#""minecraft:custom_components": ["demo:shake", "demo:roll"]"#,
    );
    let mut cx = third_party();
    cx.beta_apis = true;
    loads(&json, &cx)
}

#[test]
fn the_custom_component_list_becomes_keyed() {
    let document = listed_custom_components();
    let customs: Vec<&CustomComponent> = document
        .components
        .iter()
        .filter_map(|e| match e {
            ComponentRef::Custom(c) => Some(c),
            _ => None,
        })
        .collect();
    assert_eq!(
        customs.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
        ["demo:shake", "demo:roll"]
    );
}

/// The game keeps the custom component list of 1.21.60 only in the side-car; we also key each
/// entry, as an entry with empty data.
#[test]
fn a_listed_custom_component_of_1_21_60_is_keyed_and_kept_in_the_side_car() {
    let json = item(
        "1.21.60",
        "demo:x",
        r#""minecraft:custom_components": ["demo:shake"]"#,
    );
    let document = loads(&json, &third_party());
    assert!(
        document
            .components
            .iter()
            .any(|e| matches!(e, ComponentRef::Custom(c) if c.name == "demo:shake"))
    );
    let list = document.deprecated.custom_components_v1.clone().unwrap();
    assert_eq!(
        list,
        bedrock_addon_json::from_str_jsonc(r#"[{"name": "demo:shake", "data": {}}]"#).unwrap()
    );
}

/// The duration is the file's: the game divides the ticks by 20 as integers (1.6 s is 32 ticks,
/// read back as 1.0 s); we keep the 1.6 s the file has.
#[test]
fn a_legacy_use_duration_is_rebuilt_into_use_modifiers() {
    let json = item("1.21.0", "demo:x", r#""minecraft:use_duration": 1.6"#);
    let document = loads(&json, &third_party());
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert!((modifiers.use_duration - 1.6).abs() < 1e-6);
    assert!(modifiers.emit_vibrations);
    assert_eq!(modifiers.start_using, StartUsing::IfFirst);
}

#[test]
fn a_legacy_use_duration_beside_use_modifiers_wins_and_the_use_starts_always() {
    let both = item(
        "1.21.0",
        "demo:x",
        r#""minecraft:use_duration": 2.0, "minecraft:use_modifiers": {"use_duration": 0.5}"#,
    );
    let modifiers = loads(&both, &third_party())
        .components
        .get::<UseModifiers>()
        .unwrap()
        .clone();
    assert!((modifiers.use_duration - 2.0).abs() < 1e-6);
    assert_eq!(modifiers.start_using, StartUsing::Always);
}

/// The vanilla apple has `use_modifiers` alone: no legacy use duration writes over it.
#[test]
fn use_modifiers_without_a_legacy_use_duration_keep_their_duration() {
    let json = item(
        "1.21.0",
        "minecraft:apple",
        r#""minecraft:use_modifiers": {"use_duration": 1.6}"#,
    );
    let modifiers = loads(&json, &allowlisted())
        .components
        .get::<UseModifiers>()
        .unwrap()
        .clone();
    assert!((modifiers.use_duration - 1.6).abs() < 1e-6);
}
