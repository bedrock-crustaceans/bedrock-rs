//! Upgrade: the component-side upgrades of the older component shapes, and what an older
//! document's components hold after the steps.

use bedrock_addon_core::molang::{Molang, MolangSource};
use bedrock_addon_family_entity_server::component::older::{
    ApplyKnockbackRulesV1_8_0, PushableByEntityV1_26_20, PushableByEntityV1_26_30, TrailV1_26_60,
};
use bedrock_addon_family_entity_server::component::{
    ApplyKnockbackRules, ExperienceReward, ExtraKnockbackApproach, KnockbackMode, PushMode,
    PushableByEntity, Trail, TrailPlacementChecks, TrailShape,
};

use crate::common::component::*;
use crate::common::doc;

#[test]
fn a_floor_knockback_preset_upgrades_with_the_1_26_30_defaults() {
    // Every preset gets
    // `extra_knockback_approach: reapply_default`, `knockback_mode: relative_horizontal`,
    // `scale_with_damage: false`, `slowdown_scale` at its default.
    let (floor, d) = older(
        ApplyKnockbackRulesV1_8_0::read,
        r#"{"presets": [{"horizontal_power": 0.6, "vertical_power": -0.6, "vertical_velocity_cap": -0.4,
                         "check_if_target_is_immersed_in_water": true, "filter": {"test": "is_family", "value": "player"}}]}"#,
    );
    assert!(d.is_empty(), "{d:?}");
    let upgraded = ApplyKnockbackRules::from(floor.expect("reads"));
    let preset = &upgraded.presets[0];
    assert_eq!(preset.horizontal_power, 0.6);
    assert!(preset.check_if_target_is_immersed_in_water);
    assert!(preset.filter.is_some());
    assert_eq!(
        preset.extra_knockback_approach,
        ExtraKnockbackApproach::ReapplyDefault
    );
    assert_eq!(preset.knockback_mode, KnockbackMode::RelativeHorizontal);
    assert_eq!(preset.slowdown_scale, 0.5);
}

/// The presets carried from 1.26.30 to 1.26.40 get `require_collision_overlap: false`.
#[test]
fn pushable_by_entity_presets_carried_to_1_26_40_do_not_require_overlap() {
    let (old, d) = older(
        PushableByEntityV1_26_30::read,
        r#"{"presets": [{"push_mode": "ball"}, {"strength_multiplier": 0.1}]}"#,
    );
    assert!(d.is_empty(), "{d:?}");
    let new = PushableByEntity::from(old.expect("reads"));
    assert_eq!(new.presets.len(), 2);
    assert!(new.presets.iter().all(|p| !p.require_collision_overlap));
    assert_eq!(new.presets[0].push_mode, PushMode::Ball);
    assert_eq!(new.use_default_with_overlap_check, None);
}

/// A 1.26.30 `pushable_by_entity` without presets carried to 1.26.40 sets the hidden flag
/// `use_default_with_overlap_check` to `false`, and writes it.
#[test]
fn pushable_by_entity_without_presets_carried_to_1_26_40_turns_the_overlap_check_off() {
    let (empty, _) = older(PushableByEntityV1_26_30::read, r#"{"presets": []}"#);
    let new = PushableByEntity::from(empty.expect("reads"));
    assert_eq!(new.use_default_with_overlap_check, Some(false));
    assert_eq!(
        write(&new),
        json(r#"{"presets": [], "use_default_with_overlap_check": false}"#)
    );
}

#[test]
fn an_empty_1_26_20_pushable_by_entity_upgrades_without_presets_or_overlap_check() {
    // The pushable split step writes `pushable_by_entity {}`, the memberless
    // 1.26.20 component, which carries to `{presets: []}`.
    let (marker, d) = older(PushableByEntityV1_26_20::read, "{}");
    assert!(d.is_empty(), "{d:?}");
    let latest = PushableByEntity::from(PushableByEntityV1_26_30::from(marker.expect("reads")));
    assert!(latest.presets.is_empty());
    assert!(!latest.uses_default_with_overlap_check());
}

/// The 1.26.0 fold moves the one element of an array into its empty scalar.
#[test]
fn a_single_element_array_folds_into_an_empty_scalar() {
    let (mut empty_scalar, _) = strict::<ExperienceReward>(
        r#"{"on_death": "", "on_death_array": ["query.last_hit_by_player ? 5 : 0"]}"#,
    );
    empty_scalar.fold_single_element_arrays();
    assert_eq!(
        empty_scalar
            .on_death
            .as_ref()
            .and_then(Molang::source)
            .map(MolangSource::as_str),
        Some("query.last_hit_by_player ? 5 : 0")
    );
    assert_eq!(empty_scalar.on_death_array, None);
}

#[test]
fn a_single_element_array_folds_into_an_absent_scalar() {
    let (mut absent_scalar, _) = strict::<ExperienceReward>(r#"{"on_bred_array": [7]}"#);
    absent_scalar.fold_single_element_arrays();
    assert_eq!(absent_scalar.on_bred, Some(Molang::Const(7.0)));
}

#[test]
fn a_two_element_array_is_not_folded() {
    let (mut unchanged, _) =
        strict::<ExperienceReward>(r#"{"on_death": "", "on_death_array": [1, 2]}"#);
    let before = unchanged.clone();
    unchanged.fold_single_element_arrays();
    assert_eq!(unchanged, before);
}

#[test]
fn a_single_element_array_beside_a_set_scalar_is_not_folded() {
    let (mut unchanged, _) =
        strict::<ExperienceReward>(r#"{"on_death": "3", "on_death_array": [1]}"#);
    let before = unchanged.clone();
    unchanged.fold_single_element_arrays();
    assert_eq!(unchanged, before);
}

/// The crate's 1.16.0 step writes `use_legacy_price_formula: true` into an older
/// `economy_trade_table` that has none, while the typed default is `false`.
#[test]
fn an_older_economy_trade_table_keeps_the_legacy_price_formula() {
    let (components, _) = written_components(&wrapped(
        "1.15.0",
        "minecraft:economy_trade_table",
        r#"{"table": "trading/economy_trades/farmer_trades.json"}"#,
    ));
    assert_eq!(
        at(
            &member(&components, "minecraft:economy_trade_table"),
            "use_legacy_price_formula"
        ),
        Some(json("true"))
    );
}

/// `teleport.light_teleport_chance`: the typed default 0.01, and an older enderman's
/// `lightTeleportChance` of 0.01 stays 0.01. The game's rewrite of it to 0.05 is a fixer op of
/// the 1.2.0 gate, below the crate's floor (documented, not implemented), so
/// no document the crate reads meets it.
#[test]
fn an_older_enderman_s_light_teleport_chance_is_kept() {
    let text = doc(
        "1.16.0",
        r#"{"description": {"identifier": "minecraft:enderman"},
            "components": {"minecraft:teleport": {"lightTeleportChance": 0.01, "randomTeleports": true}}}"#,
    );
    let (components, _) = written_components(&text);
    let teleport = member(&components, "minecraft:teleport");
    assert_eq!(at(&teleport, "light_teleport_chance"), Some(json("0.01")));
    assert_eq!(at(&teleport, "random_teleports"), Some(json("true")));
}

/// The 1.26.70 trail from each member of the 1.26.60 one: the renamed members, the radius as a
/// `square`, the replaceable blocks as the one placement condition, forcing as no checks.
#[test]
fn trail_1_26_60_converts_to_1_26_70() {
    let convert = |text: &str| {
        let (old, d) = older(TrailV1_26_60::read, text);
        assert!(d.is_empty(), "{text}: {d:?}");
        write(&Trail::from(old.expect("reads")))
    };
    let defaults = json(
        r#"{"block_type": "air", "offset": [0, 0, 0], "shape": "corners", "extent": 0,
            "placement_checks": "block", "place_only_on_block_position_change": false,
            "placement_conditions": [{"y_offset": 0, "block_types": ["minecraft:air"]}]}"#,
    );
    let with = |members: &str| {
        let mut table = defaults.clone();
        let changed = json(members);
        for (key, value) in changed.as_object().expect("an object") {
            table
                .as_object_mut()
                .expect("an object")
                .insert(key.as_str(), value.clone());
        }
        table
    };
    assert_eq!(convert("{}"), defaults);
    assert_eq!(
        convert(r#"{"radius": 4}"#),
        with(r#"{"shape": "square", "extent": 4}"#)
    );
    assert_eq!(
        convert(r#"{"replaceable_blocks": ["minecraft:grass"]}"#),
        with(r#"{"placement_conditions": [{"y_offset": 0, "block_types": ["minecraft:grass"]}]}"#)
    );
    assert_eq!(
        convert(r#"{"force_replace_matched_blocks": true}"#),
        with(r#"{"placement_checks": "none"}"#)
    );
    assert_eq!(
        convert(r#"{"spawn_filter": {"test": "on_ground"}, "spawn_offset": [1, 2, 3]}"#),
        with(r#"{"placement_filter": {"test": "on_ground"}, "offset": [1, 2, 3]}"#)
    );
    let (old, _) = older(TrailV1_26_60::read, r#"{"radius": 0}"#);
    let square = Trail::from(old.expect("reads"));
    assert_eq!(
        square.shape,
        TrailShape::Square,
        "radius 0 is a square of one block"
    );
    assert_eq!(square.placement_checks, TrailPlacementChecks::Block);
}
