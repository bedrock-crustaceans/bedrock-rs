//! `boss`, `burns_in_daylight`, `damage_over_time`, `exhaustion_values`, `insomnia`, `attack`,
//! `spell_effects`, `strength` and `healable`: their values, defaults and refused input.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    Boss, BurnsInDaylight, DamageOverTime, EquipmentSlot, ExhaustionValues, Insomnia,
};

use crate::common::component::*;

#[test]
fn boss_reads_its_schema_defaults() {
    let (boss, d) = strict::<Boss>("{}");
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(boss, Boss::default());
    assert_eq!(boss.name, "");
    assert!(!boss.should_darken_sky);
    assert_eq!(boss.hud_range, 55);
}

#[test]
fn a_string_boss_hud_range_is_refused_by_a_strict_read() {
    let (boss, d) = read_as::<Boss>(r#"{"hud_range": "55"}"#, ConvertMode::Strict);
    assert!(boss.is_none(), "dropped");
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/invalid_type"),
        Severity::Error,
        "hud_range"
    ));
}

#[test]
fn a_string_boss_hud_range_takes_the_default_in_the_lenient_conversion() {
    let (boss, d) = lenient::<Boss>(r#"{"hud_range": "40", "should_darken_sky": true}"#);
    assert_eq!(boss.hud_range, 55);
    assert!(boss.should_darken_sky, "the other members are kept");
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/invalid_value"),
        Severity::Info,
        "hud_range"
    ));
}

#[test]
fn burns_in_daylight_protects_the_head_by_default() {
    let (default, _) = strict::<BurnsInDaylight>("{}");
    assert_eq!(default.protection_slot, EquipmentSlot::ArmorHead);
}

#[test]
fn burns_in_daylight_reads_a_protection_slot() {
    let chest = round_trip::<BurnsInDaylight>(r#"{"protection_slot": "slot.armor.chest"}"#);
    assert_eq!(chest.protection_slot, EquipmentSlot::ArmorChest);
}

#[test]
fn burns_in_daylight_refuses_an_unknown_protection_slot() {
    let (bad, d) = read_as::<BurnsInDaylight>(
        r#"{"protection_slot": "slot.armor.hat"}"#,
        ConvertMode::Strict,
    );
    assert!(bad.is_none());
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_enum_value",
            Severity::Error,
            "protection_slot"
        ),
        "{d:?}"
    );
}

#[test]
fn damage_over_time_hurts_by_one_by_default() {
    assert_eq!(DamageOverTime::default().damage_per_hurt, 1);
}

#[test]
fn insomnia_starts_after_three_days_by_default() {
    assert_eq!(Insomnia::default().days_until_insomnia, 3.0);
}

#[test]
fn exhaustion_values_from_an_empty_object_are_the_vanilla_defaults() {
    // The 1.18.30 step writes `{}` for the player; the typed read fills the defaults vanilla's
    // legacy parser used.
    let (values, _) = strict::<ExhaustionValues>("{}");
    assert_eq!(values.heal, 6.0);
    assert_eq!(values.jump, 0.05);
    assert_eq!(values.sprint_jump, 0.2);
    assert_eq!(values.mine, 0.005);
    assert_eq!(values.attack, 0.1);
    assert_eq!(values.damage, 0.1);
    assert_eq!(values.walk, 0.0);
    assert_eq!(values.sprint, 0.01);
    assert_eq!(values.swim, 0.01);
    assert_eq!(values.lunge, 4.0);
}

/// Vanilla's player file writes `""`, which the legacy parser reads as all defaults.
#[test]
fn an_empty_string_exhaustion_values_is_the_defaults_in_the_lenient_conversion() {
    let (values, d) = lenient::<ExhaustionValues>(r#""""#);
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(values, ExhaustionValues::default());
}

#[test]
fn an_empty_string_exhaustion_values_is_refused_by_a_strict_read() {
    let (strict, d) = read_as::<ExhaustionValues>(r#""""#, ConvertMode::Strict);
    assert!(strict.is_none(), "{d:?}");
    assert!(
        has(&d, |c| c.id() == "core/invalid_type", Severity::Error, ""),
        "{d:?}"
    );
}

// ---- attack, spell_effects, strength, healable: read inside a document ----

#[test]
fn attack_reads_its_typed_values() {
    assert_members(
        "1.26.60",
        "minecraft:attack",
        &engine("attack.json"),
        r#"{"damage": {"min": 4, "max": 4}, "effect_name": "poison", "effect_duration": 2.5,
            "effect_amplifier": 3}"#,
    );
}

/// The defaults: damage 0..0, no effect, duration 0, amplifier 0.
#[test]
fn attack_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_members(
            version,
            "minecraft:attack",
            &engine("empty.json"),
            r#"{"damage": {"min": 0, "max": 0}, "effect_name": "", "effect_duration": 0,
                "effect_amplifier": 0}"#,
        );
    }
}

/// Below 1.26.60 a scalar `damage` is min = max; `effect_amplifier` is read by the legacy parser
/// too.
#[test]
fn attack_takes_a_scalar_damage_below_1_26_60() {
    let found = written(
        "1.26.50",
        "minecraft:attack",
        &engine("attack_scalar_damage.json"),
    );
    assert!(
        has_members(
            &found,
            &json(r#"{"effect_name": "hunger", "effect_duration": 3.5, "effect_amplifier": 2}"#)
        ),
        "{found:?}"
    );
    let damage = at(&found, "damage").expect("damage");
    assert_eq!(damage, json("5"));
}

#[test]
fn a_string_attack_damage_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:attack",
        &engine("attack_string_damage.json"),
        "damage",
        "core/invalid_type",
    );
}

/// The six members of an effect at 1.26.60.
#[test]
fn spell_effects_read_their_effects() {
    assert_members(
        "1.26.60",
        "minecraft:spell_effects",
        &engine("spell_effects.json"),
        r#"{"add_effects": [{"effect": "speed", "duration": 2.5, "amplifier": 3, "ambient": true,
            "visible": false, "display_on_screen_animation": true}], "remove_effects": ["slowness"]}"#,
    );
}

/// The legacy reader keeps `"duration": "infinite"`.
#[test]
fn a_legacy_spell_effect_keeps_an_infinite_duration() {
    assert_members(
        "1.26.50",
        "minecraft:spell_effects",
        &engine("spell_effects_infinite_duration.json"),
        r#"{"add_effects": [{"effect": "regeneration", "duration": "infinite", "amplifier": 2,
            "ambient": true, "visible": false, "display_on_screen_animation": true}],
            "remove_effects": ["poison"]}"#,
    );
}

#[test]
fn spell_effects_read_their_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_members(
            version,
            "minecraft:spell_effects",
            &engine("empty.json"),
            r#"{"add_effects": [], "remove_effects": []}"#,
        );
    }
}

#[test]
fn a_string_add_effects_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:spell_effects",
        &engine("spell_effects_string_add_effects.json"),
        "add_effects",
        "core/invalid_type",
    );
}

/// An effect of `add_effects` takes its defaults: amplifier 0, ambient false, visible true, no
/// animation, duration 0.
#[test]
fn a_spell_effect_takes_its_defaults() {
    assert_members(
        "1.26.60",
        "minecraft:spell_effects",
        r#"{"add_effects": [{"effect": "speed"}]}"#,
        r#"{"add_effects": [{"effect": "speed", "duration": 0, "amplifier": 0, "ambient": false,
            "visible": true, "display_on_screen_animation": false}]}"#,
    );
}

/// A single string `remove_effects` is its one element below 1.26.60 (vanilla's 1.15
/// `zombie_villager`).
#[test]
fn a_lone_removed_effect_is_a_list_below_1_26_60() {
    assert_members(
        "1.26.50",
        "minecraft:spell_effects",
        r#"{"add_effects": [{"duration": 100, "effect": "strength"}], "remove_effects": "weakness"}"#,
        r#"{"remove_effects": ["weakness"]}"#,
    );
}

#[test]
fn a_lone_removed_effect_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:spell_effects",
        r#"{"remove_effects": "bad_omen"}"#,
        "remove_effects",
        "core/invalid_type",
    );
}

/// The 1.26.60 template's `strength`: value 7, max 12.
#[test]
fn strength_reads_its_values() {
    let (components, _) = written_components(&engine("template_1_26_60.json"));
    assert_eq!(
        member(&components, "minecraft:strength"),
        json(r#"{"value": 7, "max": 12}"#)
    );
}

#[test]
fn strength_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_eq!(
            written(version, "minecraft:strength", &engine("empty.json")),
            json(r#"{"value": 1, "max": 5}"#),
            "{version}"
        );
    }
}

/// At 1.26.60: an item as a string or `{name}`, its `result_item`, `heal_amount`, `effects`
/// (duration `"infinite"` kept as text), `force_use`, `filters`.
#[test]
fn healable_reads_its_items() {
    let found = written("1.26.60", "minecraft:healable", &engine("healable.json"));
    assert_eq!(
        at(&found, "items/0/item"),
        Some(json(r#""minecraft:apple""#))
    );
    assert_eq!(at(&found, "items/0/heal_amount"), Some(json("1")));
    assert_eq!(at(&found, "items/1/heal_amount"), Some(json("4")));
    assert_eq!(
        at(&found, "items/1/result_item"),
        Some(json(r#""minecraft:stick""#))
    );
    assert_eq!(
        at(&found, "items/1/effects"),
        Some(json(
            r#"[{"name": "regeneration", "duration": "infinite", "amplifier": 2, "chance": 0.25}]"#
        ))
    );
    assert_eq!(at(&found, "force_use"), Some(json("true")));
    assert_eq!(
        at(&found, "filters"),
        Some(json(
            r#"{"test": "is_family", "subject": "self", "value": "player"}"#
        ))
    );
}

#[test]
fn healable_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_members(
            version,
            "minecraft:healable",
            &engine("empty.json"),
            r#"{"items": [], "force_use": false}"#,
        );
    }
}

/// An effect's defaults: amplifier 1, chance 1.0, duration 0.
#[test]
fn a_healable_effect_takes_its_defaults() {
    assert_members(
        "1.26.60",
        "minecraft:healable",
        r#"{"items": [{"item": "minecraft:apple", "effects": [{"name": "speed"}]}]}"#,
        r#"{"items": [{"item": "minecraft:apple", "heal_amount": 1, "effects": [{"name": "speed", "duration": 0, "amplifier": 1, "chance": 1.0}]}]}"#,
    );
}

#[test]
fn a_lone_healable_effect_object_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:healable",
        &engine("healable_lone_effect.json"),
        "effects",
        "core/invalid_type",
    );
}

#[test]
fn a_lone_healable_effect_object_is_one_effect_below_1_26_60() {
    let lone = written(
        "1.26.50",
        "minecraft:healable",
        &engine("healable_lone_effect.json"),
    );
    assert_eq!(
        at(&lone, "items/0/effects/0/name"),
        Some(json(r#""regeneration""#))
    );
    assert_eq!(
        at(&lone, "items/0/effects").and_then(|e| e.as_array().map(Vec::len)),
        Some(1)
    );
}

#[test]
fn a_string_healable_item_is_the_item_below_1_26_60() {
    let strings = written(
        "1.26.50",
        "minecraft:healable",
        &engine("healable_string_item.json"),
    );
    assert_eq!(
        at(&strings, "items/0/item"),
        Some(json(r#""minecraft:apple""#))
    );
}

#[test]
fn healable_reads_its_items_below_1_26_60() {
    let legacy = written(
        "1.26.50",
        "minecraft:healable",
        &engine("healable_legacy.json"),
    );
    assert_eq!(at(&legacy, "items/0/heal_amount"), Some(json("3")));
    assert_eq!(
        at(&legacy, "items/0/effects/0/duration"),
        Some(json(r#""infinite""#))
    );
    assert_eq!(at(&legacy, "force_use"), Some(json("true")));
}
