//! Write: the components written back, their round trips and written shape.

use bedrock_addon_core::shared::Filter;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    ApplyKnockbackRules, Barter, Boss, DamageOverTime, ExhaustionValues, ExperienceReward,
    Flocking, Home, IgnoreCannotBeAttacked, InputGroundControlled, InstantDespawn,
    IsHiddenWhenInvisible, JumpDynamic, KnockbackPreset, OnEquipmentChanged, Physics, Projectile,
    ProjectileAnchor, ProjectileOffset, PushMode, PushableByEntity, RendersWhenInvisible,
    RestrictionType, RotationAxisAligned, RotationLockedToVehicle, ShouldBounce, SkipData,
    SpawnOnDeath, TradeTable, UsesLegacyFriction, WitherTargetHighestDamage,
};
use bedrock_addon_json::Object;

use crate::common::component::*;
use crate::common::reparse;

#[test]
fn the_boss_values_of_the_wither_and_the_dragon_round_trip() {
    // The 1.10.0 step writes these values; author-written members stay.
    let wither = round_trip::<Boss>(
        r#"{"name": "entity.wither.name", "should_darken_sky": true, "hud_range": 55}"#,
    );
    assert!(wither.should_darken_sky);
    assert_eq!(wither.name, "entity.wither.name");
    let dragon = round_trip::<Boss>(r#"{"should_darken_sky": false, "hud_range": 125}"#);
    assert_eq!(dragon.hud_range, 125);
}

#[test]
fn damage_over_time_round_trips() {
    let dot = round_trip::<DamageOverTime>(r#"{"damage_per_hurt": 2, "time_between_hurt": 0.5}"#);
    assert_eq!(dot.damage_per_hurt, 2);
    assert_eq!(dot.time_between_hurt, 0.5);
}

#[test]
fn insomnia_round_trips() {
    use bedrock_addon_family_entity_server::component::Insomnia;
    let insomnia = round_trip::<Insomnia>(r#"{"days_until_insomnia": 2.5}"#);
    assert_eq!(insomnia.days_until_insomnia, 2.5);
}

#[test]
fn exhaustion_values_round_trip() {
    let custom = round_trip::<ExhaustionValues>(r#"{"heal": 3, "walk": 0.25}"#);
    assert_eq!(custom.heal, 3.0);
}

#[test]
fn ignore_cannot_be_attacked_writes_its_filters_back() {
    let value = round_trip::<IgnoreCannotBeAttacked>(
        r#"{"filters": {"test": "is_family", "subject": "other", "value": "player"}}"#,
    );
    assert!(matches!(value.filters, Some(Filter::Test(_))));
    assert_eq!(
        write(&value),
        json(r#"{"filters": {"test": "is_family", "subject": "other", "value": "player"}}"#)
    );
}

#[test]
fn instant_despawn_without_removing_children_round_trips() {
    // The step turns `despawn {}` into `instant_despawn {remove_child_entities: false}`.
    let value = round_trip::<InstantDespawn>(r#"{"remove_child_entities": false}"#);
    assert_eq!(value, InstantDespawn::default());
    assert_eq!(write(&value), json(r#"{"remove_child_entities": false}"#));
}

#[test]
fn spawn_on_death_round_trips_with_its_range_and_filters() {
    let value = round_trip::<SpawnOnDeath>(
        r#"{"entity_to_spawn": "minecraft:slime", "spawn_amount": 2,
            "additional_spawn_range": {"min": 0, "max": 2}, "inherit_parent_name": false,
            "spawn_method": "born", "filters": {"test": "is_baby", "value": false}}"#,
    );
    assert_eq!(value.entity_to_spawn, "minecraft:slime");
    assert_eq!(value.additional_spawn_range.max, 2);
    assert!(value.filters.is_some());
}

#[test]
fn the_guardian_s_home_round_trips() {
    // The guardian's `home { restriction_radius: 16 }`.
    let value = round_trip::<Home>(r#"{"restriction_radius": 16}"#);
    assert_eq!(value.restriction_radius, 16);
    assert_eq!(value.restriction_type, RestrictionType::None);
}

/// A marker's stray member, kept as unknown, is written back.
#[test]
fn a_marker_s_stray_member_is_written_back() {
    let (marker, d) = strict::<RotationLockedToVehicle>(&fixture("marker_stray_member.json"));
    assert_eq!(
        d.unknown()
            .get(&bedrock_addon_json::JsonPath::new(), "stray"),
        Some(&json("1"))
    );
    assert_eq!(write_with(&marker, d.unknown()), json(r#"{"stray": 1}"#));
}

/// The markers that the steps insert (`renders_when_invisible` for the spider,
/// `is_hidden_when_invisible` for the player, `input_ground_controlled`, the renamed
/// `rotation_axis_aligned`, `uses_legacy_friction` for a custom entity) round-trip as `{}`.
#[test]
fn the_inserted_markers_round_trip_as_an_empty_object() {
    inserted_marker::<RendersWhenInvisible>();
    inserted_marker::<IsHiddenWhenInvisible>();
    inserted_marker::<InputGroundControlled>();
    inserted_marker::<RotationAxisAligned>();
    inserted_marker::<UsesLegacyFriction>();
}

#[test]
fn the_1_26_0_skip_data_of_jump_dynamic_round_trips() {
    // The values the 1.26.0 step writes unconditionally.
    let value = round_trip::<JumpDynamic>(
        r#"{"regular_skip_data": {"distance_scale": 0.8, "height": 0.1, "jump_delay": 20, "animation_duration": 3},
            "fast_skip_data": {"distance_scale": 1.75, "height": 0.15, "jump_delay": 1, "animation_duration": 1}}"#,
    );
    assert_eq!(value.regular_skip_data, SkipData::regular_1_26_0());
    assert_eq!(value.fast_skip_data, SkipData::fast_1_26_0());
    assert_eq!(JumpDynamic::upgraded_1_26_0(), value);
}

#[test]
fn the_salmon_s_flocking_round_trips() {
    // The 1.13.0 step's members, with vanilla's spelling `innner_cohesion_threshold`.
    let value = round_trip::<Flocking>(
        r#"{"in_water": true, "match_variants": false, "use_center_of_mass": true, "low_flock_limit": 4,
            "high_flock_limit": 8, "goal_weight": 2.0, "loner_chance": 0.1, "influence_radius": 3.0,
            "breach_influence": 7.0, "separation_weight": 1.75, "separation_threshold": 0.95,
            "cohesion_weight": 1.85, "cohesion_threshold": 1.95, "innner_cohesion_threshold": 1.25,
            "min_height": 1.5, "max_height": 6.0, "block_distance": 1.0, "block_weight": 0.75}"#,
    );
    assert!(value.in_water);
    assert_eq!(value.innner_cohesion_threshold, 1.25);
}

#[test]
fn physics_of_the_area_effect_cloud_round_trips() {
    let value = round_trip::<Physics>(r#"{"has_gravity": true, "has_collision": false}"#);
    assert!(!value.has_collision);
    assert_eq!(
        write(&value),
        json(
            r#"{"has_collision": false, "has_gravity": true, "push_towards_closest_space": false}"#
        )
    );
}

#[test]
fn barter_round_trips_its_table() {
    let barter = round_trip::<Barter>(
        r#"{"barter_table": "loot_tables/gameplay/barter.json", "cooldown_after_being_attacked": 20}"#,
    );
    assert_eq!(barter.barter_table, "loot_tables/gameplay/barter.json");
}

#[test]
fn trade_table_round_trips() {
    let value = round_trip::<TradeTable>(
        r#"{"display_name": "entity.villager.farmer", "table": "trading/farmer_trades.json",
            "new_screen": true, "persist_trades": true, "convert_trades_economy": true}"#,
    );
    assert!(value.new_screen && value.persist_trades && value.convert_trades_economy);
}

/// A deprecated `TargetGoal` name of `wither_target_highest_damage` is dropped, not kept, and
/// left out of the write-back.
#[test]
fn a_deprecated_target_goal_name_is_left_out_of_the_write_back() {
    let (value, d) = read_as::<WitherTargetHighestDamage>(
        r#"{"must_see": true, "within_radius": 5, "entity_types": []}"#,
        ConvertMode::Strict,
    );
    let value = value.expect("the member is skipped, the value read");
    assert!(
        d.unknown()
            .get(&bedrock_addon_json::JsonPath::new(), "must_see")
            .is_none(),
        "dropped, not kept"
    );
    assert_eq!(
        write(&value),
        json(r#"{"priority": 0, "control_flags": [], "entity_types": []}"#)
    );
}

#[test]
fn on_equipment_changed_writes_the_default_slot_and_events() {
    let value = round_trip::<OnEquipmentChanged>(
        r#"{"slots": [{"slot": "slot.armor.head", "on_equip": "x:helmet_on", "on_unequip": "x:helmet_off"},
                      {"on_equip": "x:held"}]}"#,
    );
    assert_eq!(
        write(&value),
        json(
            r#"{"slots": [{"slot": "slot.armor.head", "on_equip": "x:helmet_on", "on_unequip": "x:helmet_off"},
                          {"slot": "slot.weapon.mainhand", "on_equip": "x:held", "on_unequip": ""}]}"#
        )
    );
}

#[test]
fn the_iron_golem_s_knockback_preset_round_trips() {
    // The rescaled values of the 1.26.20 step (iron golem ≥ 1.18.30: 1.3 × 0.4).
    let rules = round_trip::<ApplyKnockbackRules>(
        r#"{"presets": [{"horizontal_power": 0.52, "vertical_power": 0.39, "vertical_velocity_cap": 0.8,
                         "check_if_target_is_immersed_in_water": false}]}"#,
    );
    assert_eq!(rules.presets[0].horizontal_power, 0.52);
    let built = ApplyKnockbackRules::with_preset(KnockbackPreset::new(0.52, 0.39, 0.8, false));
    assert_eq!(built, rules);
}

#[test]
fn the_sulfur_cube_s_ball_preset_round_trips() {
    // retail 1.26.45 `sulfur_cube.json` uses `filters` (plural) and `ball`.
    let value = round_trip::<PushableByEntity>(
        r#"{"presets": [{"filters": {"test": "is_family", "subject": "other", "value": "player"},
                         "push_mode": "ball", "play_sound": true, "require_collision_overlap": false}]}"#,
    );
    assert_eq!(value.presets[0].push_mode, PushMode::Ball);
    assert!(!value.presets[0].require_collision_overlap);
}

#[test]
fn the_vanilla_1_26_50_arrow_round_trips() {
    let arrow = round_trip::<Projectile>(&fixture("projectile_arrow_1_26_50.json"));
    assert_eq!(arrow.anchor, ProjectileAnchor::EyeHeight);
    assert_eq!(arrow.power, 1.1);
    assert_eq!(arrow.should_bounce, ShouldBounce::IfNoDamageDealt);
    assert!(!arrow.isolated_physics);
    let on_hit = arrow.on_hit.as_ref().expect("on_hit");
    let damage = on_hit.impact_damage.as_ref().expect("impact_damage");
    assert!(damage.apply_knockback_to_blocking_targets && damage.ceil_pre_critical_damage);
    assert_eq!(damage.power_multiplier, 2.0);
    assert_eq!(
        on_hit.stick_in_ground.as_ref().map(|s| s.shake_time),
        Some(0.35)
    );
    assert_eq!(arrow.offset, ProjectileOffset::Array(vec![0.0, -0.1, 0.0]));
}

#[test]
fn projectile_spread_fire_false_is_written_back() {
    let (value, d) = strict::<Projectile>(r#"{"spread_fire": false}"#);
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(
        write(&value)
            .as_object()
            .and_then(|o| o.get("spread_fire"))
            .cloned(),
        Some(json("false"))
    );
}

/// `owner_launch_immunity_ticks`, no member of `projectile`, is kept as written in both reads.
#[test]
fn owner_launch_immunity_ticks_is_written_back_as_written() {
    for mode in [ConvertMode::Strict, ConvertMode::Lenient] {
        let (value, d) = read_as::<Projectile>(r#"{"owner_launch_immunity_ticks": 5}"#, mode);
        let written = write_with(&value.expect("kept"), d.unknown());
        assert_eq!(
            written
                .as_object()
                .and_then(|o| o.get("owner_launch_immunity_ticks"))
                .cloned(),
            Some(json("5")),
            "{mode:?}"
        );
    }
}

#[test]
fn experience_reward_round_trips_each_form() {
    let reward = round_trip::<ExperienceReward>(
        r#"{"on_bred": "Math.Random(1,7)", "on_death": {"expression": "query.last_hit_by_player ? 5 : 0", "version": 12}}"#,
    );
    assert_eq!(
        write(&reward),
        json(
            r#"{"on_bred": "Math.Random(1,7)", "on_death": {"expression": "query.last_hit_by_player ? 5 : 0", "version": 12}}"#
        )
    );
}

/// `pushable_by_block` stays memberless: it is written as the empty object.
#[test]
fn pushable_by_block_is_written_as_an_empty_object() {
    for version in ["1.26.60", "1.26.50"] {
        assert_eq!(
            written(version, "minecraft:pushable_by_block", "{}"),
            json("{}")
        );
    }
}

/// The vanilla 1.26.60 entity files, written and read again, are the same entities.
#[test]
fn the_vanilla_1_26_60_entities_round_trip() {
    for name in VANILLA_1_26_60 {
        let entity = vanilla_1_26_60(name);
        assert_eq!(reparse(&entity), entity, "{name}");
    }
}

/// A vector written as an object that leaves a coordinate out reads it as 0 and is written back
/// with all three.
#[test]
fn a_vector_object_missing_a_coordinate_is_written_with_three() {
    for (version, key, value, _, written_at) in VECTORS_MISSING_A_COORDINATE {
        let (components, _) = written_components(&wrapped(version, key, value));
        let vector = at(&member(&components, key), written_at).expect("written");
        assert_eq!(vector.as_object().map(Object::len), Some(3), "{vector:?}");
    }
}
