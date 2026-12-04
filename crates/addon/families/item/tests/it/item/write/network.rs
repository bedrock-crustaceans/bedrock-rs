//! The network NBT of an item (`network_properties`, feature `nbt`): what the server sends of
//! its components.
#![cfg(feature = "nbt")]

use super::super::common::*;

/// The components compound of the rich item's network properties.
fn rich_components() -> nbtx::Compound {
    let rich = loads(RICH, &third_party());
    let nbtx::Value::Compound(root) = rich.network_properties() else {
        panic!("not a compound");
    };
    let Some(nbtx::Value::Compound(components)) = root.get(&b"components"[..]) else {
        panic!("no components");
    };
    components.clone()
}

/// The item properties move into `item_properties`, and are not duplicated.
#[test]
fn network_properties_carry_the_item_properties() {
    let components = rich_components();
    let Some(nbtx::Value::Compound(properties)) = components.get(&b"item_properties"[..]) else {
        panic!("no item_properties");
    };
    assert!(properties.get(&b"menu_category"[..]).is_some());
    assert!(properties.get(&b"minecraft:icon"[..]).is_some());
    // moved, not duplicated
    assert!(components.get(&b"minecraft:icon"[..]).is_none());
    assert_eq!(
        properties.get(&b"max_stack_size"[..]),
        Some(&nbtx::Value::Int(16))
    );
}

#[test]
fn network_properties_keep_integers_as_int_and_reals_as_float() {
    let components = rich_components();
    let Some(nbtx::Value::Compound(damage)) = components.get(&b"minecraft:damage"[..]) else {
        panic!("no damage");
    };
    assert_eq!(damage.get(&b"value"[..]), Some(&nbtx::Value::Int(7)));
    let Some(nbtx::Value::Compound(cooldown)) = components.get(&b"minecraft:cooldown"[..]) else {
        panic!("no cooldown");
    };
    assert_eq!(
        cooldown.get(&b"duration"[..]),
        Some(&nbtx::Value::Float(0.5))
    );
}

#[test]
fn custom_components_are_not_sent() {
    assert!(rich_components().get(&b"demo:spin"[..]).is_none());
}

/// A legacy-format item is sent as a non-component-based entry.
#[test]
fn a_legacy_format_item_sends_an_empty_compound() {
    let legacy = loads(
        &item("1.10", "minecraft:camera", r#""minecraft:use_duration": 1"#),
        &allowlisted(),
    );
    assert_eq!(
        legacy.network_properties(),
        nbtx::Value::Compound(nbtx::Compound::new())
    );
}
