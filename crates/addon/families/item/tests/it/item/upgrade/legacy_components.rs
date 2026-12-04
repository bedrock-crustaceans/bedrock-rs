//! The components a step builds from legacy ones, or copies to our side-car.

use bedrock_addon_family_item::component::{Digger, UseModifiers};

use crate::item::common::*;

/// 1.20.40 → 1.20.50 `default emit_vibrations`: a `use_modifiers` built only by the moves takes
/// the type's defaults. What the game gives it was not recovered; this is our choice.
#[test]
fn a_use_modifiers_built_by_the_1_20_50_moves_emits_vibrations() {
    let json = item(
        "1.20.40",
        "minecraft:x",
        r#""minecraft:chargeable": {"movement_modifier": 0.5}"#,
    );
    let document = loads(&json, &allowlisted());
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert!(modifiers.emit_vibrations);
    assert!(modifiers.use_duration.abs() < f32::EPSILON);
    assert_eq!(modifiers.movement_modifier, Some(0.5));
}

/// 1.26.0 → 1.26.30 `digger_to_legacy_on_dig_trigger`: a triggered digger is copied to our
/// side-car key `legacy_on_dig_trigger` (vanilla's 1.26.30 side-car has no JSON key), and stays
/// in the components.
#[test]
fn a_triggered_digger_is_copied_to_legacy_on_dig_trigger() {
    let document = triggered_digger();
    assert!(document.deprecated.legacy_on_dig.is_some());
    assert!(
        document
            .components
            .get::<Digger>()
            .unwrap()
            .deprecated_on_dig
            .is_some()
    );
}
