//! Versions: what each version's shape of a component knows, and the same component read at
//! two versions.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::ExperienceReward;
use bedrock_addon_family_entity_server::component::older::{
    ApplyKnockbackRulesV1_8_0, PushableByEntityV1_26_30,
};
use bedrock_addon_json::JsonSlice;

use crate::common::component::*;
use crate::common::{cx, outcome};

#[test]
fn a_floor_knockback_preset_does_not_know_the_1_26_30_members() {
    // a document below the gate that writes a newer field gets `UnrecognizedField`.
    let (floor, d) = older(
        ApplyKnockbackRulesV1_8_0::read,
        r#"{"presets": [{"knockback_mode": "hit_direction"}]}"#,
    );
    assert!(floor.is_some());
    assert!(has(
        &d,
        |c| c.id() == "core/unrecognized_field",
        Severity::Warning,
        "presets/0/knockback_mode"
    ));
}

#[test]
fn a_1_26_30_pushable_preset_does_not_know_require_collision_overlap() {
    let (old, d) = older(
        PushableByEntityV1_26_30::read,
        r#"{"presets": [{"require_collision_overlap": true}]}"#,
    );
    assert!(old.is_some());
    assert!(has(
        &d,
        |c| c.id() == "core/unrecognized_field",
        Severity::Warning,
        "presets/0/require_collision_overlap"
    ));
}

/// The experience reward arrays of 1.21.110 (`on_bred_array`, …) as a strict read takes them.
fn experience_reward_1_21_110(mode: ConvertMode) -> (ExperienceReward, Diagnostics) {
    let mut d = Diagnostics::default();
    let reward = ExperienceReward::read_v1_21_110(
        JsonSlice {
            text: EXPERIENCE_REWARD_WITH_AN_ARRAY,
            offset: 0,
        },
        mode,
        &LoadContext::detached(),
        &mut d,
    )
    .expect("reads");
    (reward, d)
}

/// `experience_reward`'s arrays are hidden-deprecated names in 1.21.110: each is dropped with a
/// `DeprecatedMember` error, which rejects the document in both masks.
#[test]
fn experience_reward_arrays_are_deprecated_errors_in_1_21_110() {
    let (reward, d) = experience_reward_1_21_110(ConvertMode::Strict);
    assert_eq!(reward.on_bred_array, None, "dropped");
    assert!(has(
        &d,
        |c| matches!(c.id(), "core/member_deprecated"),
        Severity::Error,
        "on_bred_array"
    ));
    assert_eq!(
        d.iter().next().map(|f| f.code.to_string()).as_deref(),
        Some("member \"on_bred_array\" is deprecated")
    );
}

#[test]
fn the_lenient_conversion_keeps_the_1_21_110_experience_reward_arrays() {
    let (reward, _) = experience_reward_1_21_110(ConvertMode::Lenient);
    assert_eq!(reward.on_bred_array.map(|a| a.len()), Some(1));
}

/// From 1.26.0 the names are bound again: a plain member.
#[test]
fn experience_reward_arrays_are_members_again_from_1_26_0() {
    let (reward, d) = strict::<ExperienceReward>(EXPERIENCE_REWARD_WITH_AN_ARRAY);
    assert!(d.is_empty() && reward.on_bred_array.is_some());
}

/// An `experience_reward` with a scalar and an array member.
const EXPERIENCE_REWARD_WITH_AN_ARRAY: &str = r#"{"on_death": 1, "on_bred_array": ["1"]}"#;

/// The same template at 1.26.50: the
/// legacy read gives the same definitions; `jump_delay`'s `range_min` / `range_max` is the
/// typed `min` / `max` (the 1.26.60 builder writes `min` / `max`, Revision 1).
#[test]
fn the_1_26_60_template_s_move_controls_are_the_same_at_1_26_50() {
    let (cereal, _) = written_components(&engine("template_1_26_60.json"));
    let (legacy, found) = written_components(&engine("template_1_26_60_at_1_26_50.json"));
    assert!(quiet(&found), "{found:#?}");
    for key in [
        "minecraft:movement.basic",
        "minecraft:movement.sway",
        "minecraft:movement.skip",
        "minecraft:movement.generic",
        "minecraft:movement.amphibious",
        "minecraft:movement.jump",
        "minecraft:movement.fly",
        "minecraft:movement.hover",
        "minecraft:movement.glide",
        "minecraft:dash_action",
        "minecraft:rail_movement",
    ] {
        assert_eq!(member(&legacy, key), member(&cereal, key), "{key}");
    }
}

/// The 1.26.60 template's `timer` at 1.26.60 and at 1.26.50 (`time` written `range_min` /
/// `range_max` there): the same definition.
#[test]
fn the_template_s_timer_is_the_same_at_1_26_50() {
    let (cereal, _) = written_components(&engine("template_1_26_60.json"));
    let (legacy, _) = written_components(&engine("template_1_26_60_at_1_26_50.json"));
    assert_eq!(
        member(&legacy, "minecraft:timer"),
        member(&cereal, "minecraft:timer")
    );
}

/// At 1.26.50 the legacy range reader reads an object's `range_min` / `range_max` only, so the
/// template's `{min, max}` ranges of `economy_trade_table` keep their defaults there; every other
/// member is the 1.26.60 read's.
#[test]
fn the_template_s_economy_trade_table_is_the_same_at_1_26_50_but_for_its_ranges() {
    let (cereal, _) = written_components(&engine("template_1_26_60.json"));
    let (legacy, _) = written_components(&engine("template_1_26_60_at_1_26_50.json"));
    let mut legacy_table = member(&legacy, "minecraft:economy_trade_table");
    let mut typed_table = member(&cereal, "minecraft:economy_trade_table");
    for key in ["cured_discount", "max_cured_discount"] {
        assert!(
            legacy_table
                .as_object_mut()
                .and_then(|o| o.remove(key))
                .is_some()
        );
        assert!(
            typed_table
                .as_object_mut()
                .and_then(|o| o.remove(key))
                .is_some()
        );
    }
    assert_eq!(legacy_table, typed_table);
}

/// The members `teleport` gains in 1.26.70 are no members of a document below it.
#[test]
fn teleport_members_of_1_26_70_are_unrecognized_below_it() {
    for member in [
        "on_teleport_sound",
        "target_teleport_distance",
        "target_teleport_offset",
        "can_teleport_into_liquid",
    ] {
        let value = format!(r#"{{"{member}": 1}}"#);
        assert_error_at(
            "1.26.60",
            "minecraft:teleport",
            &value,
            &format!("minecraft:teleport/{member}"),
            "core/unrecognized_field",
        );
    }
}

/// `death_message_override` and `scale_damage_with_difficulty` are members of `impact_damage`
/// from 1.26.70 only.
#[test]
fn impact_damage_members_of_1_26_70_are_unrecognized_below_it() {
    for member in ["death_message_override", "scale_damage_with_difficulty"] {
        let value = format!(r#"{{"on_hit": {{"impact_damage": {{"{member}": "x"}}}}}}"#);
        assert_error_at(
            "1.26.60",
            "minecraft:projectile",
            &value,
            &format!("minecraft:projectile/on_hit/impact_damage/{member}"),
            "core/unrecognized_field",
        );
    }
}

/// The trail's 1.26.60 members are renamed or gone in 1.26.70: written there they are unknown
/// members, and a 1.26.60 trail still reads them.
#[test]
fn trail_old_names_at_1_26_70_are_unrecognized() {
    let value = r#"{"spawn_filter": {"test": "on_ground"}}"#;
    assert_error_at(
        "1.26.70",
        "minecraft:trail",
        value,
        "minecraft:trail/spawn_filter",
        "core/unrecognized_field",
    );
    let (_, found) = written_components(&wrapped("1.26.60", "minecraft:trail", value));
    assert!(quiet(&found), "{found:#?}");
}

/// The game binds `can_stand_on_brittle_ice` in its 1.26.60 slice alone: in a document below it
/// the name is an unknown component, which refuses the entity.
#[test]
fn can_stand_on_brittle_ice_is_an_unknown_component_below_1_26_60() {
    let key = "minecraft:can_stand_on_brittle_ice";
    let refused = outcome(&wrapped("1.26.50", key, "{}"), &cx());
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    assert_error_at("1.26.50", key, "{}", key, "core/unrecognized_component");
    // At 1.26.60 it is read.
    written("1.26.60", key, "{}");
}
