//! The validators of the item's components: a component that needs another, or needs one of
//! its own members. The game writes a requirement it can live with to the content log at level
//! 2 and fails nothing (a warning); the others refuse the item.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Document;
use bedrock_addon_family_item::Item;
use bedrock_addon_family_item::component::{BundleInteraction, Wearable};

use crate::item::common::*;

/// Loads a 1.26.30 item of `components`, which must hold a warning of `code` at the component
/// member `at` whose text holds `text`.
#[track_caller]
fn warned(components: &str, code: &str, at: &str, text: &str) -> Document<Item> {
    let document = loads(&item("1.26.30", "demo:x", components), &third_party());
    let told = finding(
        document.diagnostics(),
        code,
        &format!("minecraft:item/components/{at}"),
        text,
    );
    assert_eq!(told.severity, Severity::Warning, "{text}");
    document
}

/// Refuses a 1.26.30 item of `components` with an error of `code` at the component member `at`
/// whose text holds `text`.
#[track_caller]
fn refused(components: &str, code: &str, at: &str, text: &str) {
    let d = rejects(&item("1.26.30", "demo:x", components), &third_party());
    let told = finding(&d, code, &format!("minecraft:item/components/{at}"), text);
    assert_eq!(told.severity, Severity::Error, "{text}");
}

/// `components` with a `use_modifiers` that has a `use_duration`.
fn with_use_modifiers(components: &str) -> String {
    format!(r#"{components}, "minecraft:use_modifiers": {{"use_duration": 1.0}}"#)
}

#[test]
fn a_food_without_a_use_duration_is_a_warning() {
    warned(
        r#""minecraft:food": {"nutrition": 1}"#,
        "item/use_duration_required",
        "minecraft:food",
        "The \"minecraft:food\" component requires \"minecraft:use_modifiers > use_duration\"",
    );
}

#[test]
fn a_shooter_without_a_use_duration_is_a_warning() {
    warned(
        r#""minecraft:shooter": {}"#,
        "item/use_duration_required",
        "minecraft:shooter",
        "The \"minecraft:shooter\" component requires",
    );
}

#[test]
fn a_legacy_use_duration_satisfies_a_food() {
    let food = loads(
        &item(
            "1.21.0",
            "demo:x",
            r#""minecraft:food": {"nutrition": 1}, "minecraft:use_duration": 1.6"#,
        ),
        &third_party(),
    );
    assert!(!has_code(food.diagnostics(), "item/use_duration_required"));
}

#[test]
fn a_damage_absorption_without_a_durability_is_a_warning() {
    warned(
        r#""minecraft:damage_absorption": {"absorbable_causes": ["all"]}"#,
        "item/durability_required",
        "minecraft:damage_absorption",
        "\"minecraft:damage_absorption\" component requires a \"minecraft:durability\"",
    );
}

#[test]
fn a_durability_sensor_without_a_durability_is_a_warning() {
    warned(
        r#""minecraft:durability_sensor": {"durability_thresholds": [{"durability": 5}]}"#,
        "item/durability_required",
        "minecraft:durability_sensor",
        "\"minecraft:durability_sensor\" component requires a \"minecraft:durability\"",
    );
}

/// The bundle interaction is told and kept.
#[test]
fn a_bundle_interaction_without_a_storage_item_is_a_warning() {
    let bundle = warned(
        r#""minecraft:bundle_interaction": {}"#,
        "item/bundle_needs_storage",
        "minecraft:bundle_interaction",
        "requires a \"minecraft:storage_item\" component.",
    );
    assert!(bundle.components.contains::<BundleInteraction>());
}

#[test]
fn a_storage_item_needs_a_stack_of_one() {
    refused(
        r#""minecraft:storage_item": {}"#,
        "item/storage_needs_stack_of_one",
        "minecraft:storage_item",
        "set to 1.",
    );
    loads(
        &item(
            "1.26.30",
            "demo:x",
            r#""minecraft:storage_item": {}, "minecraft:max_stack_size": 1"#,
        ),
        &third_party(),
    );
}

#[test]
fn a_kinetic_weapon_needs_a_use_modifiers() {
    let kinetic = r#""minecraft:kinetic_weapon": {"damage_conditions": {"max_duration": 10}}"#;
    refused(
        kinetic,
        "item/kinetic_needs_use_modifiers",
        "minecraft:kinetic_weapon",
        "requires a \"minecraft:use_modifiers\" component.",
    );
    loads(
        &item("1.26.30", "demo:x", &with_use_modifiers(kinetic)),
        &third_party(),
    );
}

#[test]
fn a_kinetic_weapon_needs_one_of_its_conditions() {
    refused(
        &with_use_modifiers(r#""minecraft:kinetic_weapon": {}"#),
        "item/kinetic_needs_condition",
        "minecraft:kinetic_weapon",
        "requires at least one of \"damage_conditions\"",
    );
}

#[test]
fn a_kinetic_weapon_s_knockback_needs_a_duration_above_zero() {
    refused(
        &with_use_modifiers(
            r#""minecraft:kinetic_weapon": {"knockback_conditions": {"max_duration": 0}}"#,
        ),
        "item/kinetic_zero_duration",
        "minecraft:kinetic_weapon/knockback_conditions/max_duration",
        "\"knockback_conditions\" cannot have a \"max_duration\" of zero",
    );
}

#[test]
fn a_kinetic_weapon_s_two_minimum_speeds_exclude_each_other() {
    refused(
        &with_use_modifiers(
            r#""minecraft:kinetic_weapon": {"damage_conditions": {"min_speed": 1, "min_relative_speed": 1}}"#,
        ),
        "item/kinetic_speed_exclusive",
        "minecraft:kinetic_weapon/damage_conditions",
        "\"min_speed\" and \"min_relative_speed\" are mutually exclusive",
    );
}

#[test]
fn swing_sounds_need_one_of_their_members() {
    refused(
        r#""minecraft:swing_sounds": {}"#,
        "item/swing_sounds_empty",
        "minecraft:swing_sounds",
        "requires at least one of its fields to be defined.",
    );
}

/// The game logs it at level 3 and the item loads: a kept error, and the stack is one.
#[test]
fn a_head_wearable_without_a_stack_size_defaults_to_a_stack_of_one() {
    let worn = loads(
        &item(
            "1.26.30",
            "demo:x",
            r#""minecraft:wearable": {"slot": "slot.armor.head"}"#,
        ),
        &third_party(),
    );
    let told = finding(
        worn.diagnostics(),
        "item/wearable_stack_size",
        "minecraft:item/components/minecraft:wearable",
        "Items with the 'minecraft:wearable' component and 'slot' set to 'slot.armor.head' will default to a max stack size of 1. Use the 'minecraft:max_stack_size' component to override.",
    );
    assert_eq!((told.severity, told.kept), (Severity::Error, true));
    assert_eq!(worn.max_stack_size(), 1);
}

#[test]
fn a_head_wearable_with_a_stack_size_keeps_it() {
    let sized = loads(
        &item(
            "1.26.30",
            "demo:x",
            r#""minecraft:wearable": {"slot": "slot.armor.head"}, "minecraft:max_stack_size": 16"#,
        ),
        &third_party(),
    );
    assert!(!has_code(sized.diagnostics(), "item/wearable_stack_size"));
    assert_eq!(sized.max_stack_size(), 16);
    assert_eq!(sized.components.get::<Wearable>().unwrap().protection, 0);
}
