//! The steps whose output depends on the document: each test runs one step of the chain on an
//! input of its own (the step's base with the given `components`) and compares the output's
//! `components` with the expected ones.

use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::versioning::testing::{Checks, FailureKind, Run, StepOutput, step_output};
use bedrock_addon_core::versioning::{Upgrade, VersionStruct};
use bedrock_addon_family_entity_server::history::{
    v1_12_0, v1_13_0, v1_15_0, v1_16_0, v1_18_10, v1_20_0, v1_20_70, v1_21_20, v1_21_70, v1_21_89,
    v1_21_120, v1_21_130, v1_26_0, v1_26_30,
};
use bedrock_addon_json::Object;
use bedrock_addon_json::Value;

use crate::common::json;

/// One step of the chain and the document its cases start from.
struct Case {
    /// The step's base document.
    base: Value,
    /// Runs the step on a document.
    step: fn(&Value, Run, &Checks<'_>) -> Result<StepOutput, FailureKind>,
    /// The identifier the base names.
    identifier: String,
}

impl Case {
    /// The step of `S` on `base` (JSON text).
    fn of<S>(base: &str) -> Self
    where
        S: Upgrade + VersionStruct,
        S::Next: VersionStruct,
    {
        let base = json(base);
        let identifier = base
            .as_object()
            .and_then(|b| b.get("description"))
            .and_then(Value::as_object)
            .and_then(|d| d.get("identifier"))
            .and_then(Value::as_str)
            .map_or_default(std::borrow::ToOwned::to_owned);
        Self {
            base,
            step: |input, run, checks| step_output::<S>(input, run, checks),
            identifier,
        }
    }

    /// Runs the step on `input` with the default run settings.
    fn run(&self, input: &Value) -> Result<StepOutput, FailureKind> {
        self.run_with(input, Run::default())
    }

    /// Runs the step on `input` with `settings`.
    fn run_with(&self, input: &Value, settings: Run) -> Result<StepOutput, FailureKind> {
        let checks = Checks {
            identifier: &self.identifier,
            actor_type: ActorType::for_entity(&self.identifier, None),
            ..Checks::default()
        };
        (self.step)(input, settings, &checks)
    }
}

/// The base with its `components` replaced by `components` (JSON text) and, when given, a
/// group `g` holding `group`.
fn input(base: &Value, components: &str, group: Option<&str>) -> Value {
    let mut input = base.clone();
    let object = input.as_object_mut().expect("an object base");
    object.insert("components", json(components));
    if let Some(group) = group {
        let mut groups = Object::new();
        groups.insert("g", json(group));
        object.insert("component_groups", groups);
    }
    input
}

/// Runs the step over `components` (and `group`) and requires `expected_components` (and
/// `expected_group`) in the output; with `section_a`, the skipped run must leave the input as
/// it was.
fn expect(
    probe: &Case,
    components: &str,
    group: Option<&str>,
    expected_components: &str,
    expected_group: Option<&str>,
    section_a: bool,
) -> Result<(), &'static str> {
    let given = input(&probe.base, components, group);
    let out = probe.run(&given).map_err(|_| "the step does not run")?;
    let payload = out.payload.as_object().ok_or("no payload")?;
    if payload.get("components") != Some(&json(expected_components)) {
        eprintln!(
            "components: {}",
            bedrock_addon_json::to_text(&out.payload).unwrap_or_default()
        );
        return Err("components differ");
    }
    if let Some(expected) = expected_group {
        let group = payload
            .get("component_groups")
            .and_then(Value::as_object)
            .and_then(|g| g.get("g"));
        if group != Some(&json(expected)) {
            eprintln!(
                "group: {}",
                bedrock_addon_json::to_text(&out.payload).unwrap_or_default()
            );
            return Err("the group differs");
        }
    }
    if section_a {
        let skipped = probe
            .run_with(
                &given,
                Run {
                    original_version: None,
                    skip_section_a: true,
                },
            )
            .map_err(|_| "the step does not run")?;
        let payload = skipped.payload.as_object().ok_or("no payload")?;
        if payload.get("components") != Some(&json(components)) {
            return Err("a section-A op ran with do_not_upgrade");
        }
    }
    Ok(())
}

fn type_family_mob(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:type_family": {"family": ["a", "mob"]}, "minecraft:pushable": {"is_pushable": true, "is_pushable_by_piston": true}}"#,
        Some(r#"{"minecraft:type_family": {"family": "b"}}"#),
        r#"{"minecraft:type_family": {"family": ["a", "mob", "mob"]}, "minecraft:pushable": {"is_pushable": true, "is_pushable_by_piston": true}}"#,
        Some(r#"{"minecraft:type_family": {"family": ["b", "mob"]}}"#),
        true,
    )
}

fn damage_sensor_triggers(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:damage_sensor": [{"cause": "fall", "filters": {"test": "a"}, "event": "x:e"}], "minecraft:pushable": {}}"#,
        Some(r#"{"minecraft:damage_sensor": {"cause": "fire"}}"#),
        r#"{"minecraft:damage_sensor": {"triggers": [{"on_damage": {"filters": {"test": "a"}, "event": "x:e"}, "cause": "fall"}]}, "minecraft:pushable": {"is_pushable": true, "is_pushable_by_piston": true}}"#,
        Some(r#"{"minecraft:damage_sensor": {"triggers": [{"cause": "fire"}]}}"#),
        false,
    )
}

fn hurt_when_wet(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:hurt_when_wet": {"value": true}, "minecraft:pushable": {}}"#,
        None,
        r#"{"minecraft:pushable": {"is_pushable": true, "is_pushable_by_piston": true}, "minecraft:hurt_on_condition": {"damage_conditions": [{"filters": {"test": "in_water_or_rain", "operator": "==", "value": true}, "cause": "drowning", "damage_per_tick": 1}]}}"#,
        None,
        false,
    )
}

fn fall_damage(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:fall_damage": {"value": 0.5}, "minecraft:pushable": {}}"#,
        Some(
            r#"{"minecraft:fall_damage": {"value": 0}, "minecraft:damage_sensor": {"cause": "fall", "deals_damage": true}}"#,
        ),
        r#"{"minecraft:pushable": {"is_pushable": true, "is_pushable_by_piston": true}, "minecraft:damage_sensor": {"triggers": [{"deals_damage": true, "damage_multiplier": 0.5, "cause": "fall"}]}}"#,
        Some(
            r#"{"minecraft:damage_sensor": {"triggers": [{"cause": "fall", "deals_damage": false}]}}"#,
        ),
        false,
    )
}

fn interact_interactions(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:interact": {"event": "x:a", "target": "self", "use_item": true}, "minecraft:pushable": {}}"#,
        Some(
            r#"{"minecraft:interact": [{"on_interact": {"event": "x:keep"}, "filters": {"test": "x"}}]}"#,
        ),
        r#"{"minecraft:interact": {"interactions": {"use_item": true, "on_interact": {"event": "x:a", "target": "self"}}}, "minecraft:pushable": {"is_pushable": true, "is_pushable_by_piston": true}}"#,
        Some(r#"{"minecraft:interact": {"interactions": [{"on_interact": {"event": "x:keep"}}]}}"#),
        false,
    )
}

fn swim_wander_interval(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:behavior.swim_wander": {"interval": 4}}"#,
        None,
        r#"{"minecraft:behavior.swim_wander": {"interval": 0.25}}"#,
        None,
        true,
    )
}

fn circle_around_anchor_chances(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:behavior.circle_around_anchor": {"radius_change_chance": 4, "height_change_chance": 0}}"#,
        Some(r#"{"minecraft:behavior.circle_around_anchor": {"radius_change_chance": 4}}"#),
        r#"{"minecraft:behavior.circle_around_anchor": {"radius_adjustment_chance": 0.25, "height_adjustment_chance": 1.0}}"#,
        Some(r#"{"minecraft:behavior.circle_around_anchor": {}}"#),
        true,
    )
}

fn instant_despawn(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:despawn": {}}"#,
        Some(r#"{"minecraft:despawn": {"remove_child_entities": true}}"#),
        r#"{"minecraft:instant_despawn": {"remove_child_entities": false}}"#,
        Some(r#"{"minecraft:instant_despawn": {"remove_child_entities": true}}"#),
        true,
    )
}

fn silverfish_attack_interval(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:behavior.nearest_attackable_target": {"entity_types": [{"attack_interval": 10}, {"attack_interval": 5}]}}"#,
        None,
        r#"{"minecraft:behavior.nearest_attackable_target": {"entity_types": [{}, {"attack_interval": 5}]}}"#,
        None,
        true,
    )
}

fn outskirts_and_trade_rewrites(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:dweller": {}, "minecraft:behavior.drop_item_for": {"max_dist": 6}, "minecraft:behavior.explore_outskirts": {"wait_time": 5}, "minecraft:economy_trade_table": {"table": "t"}}"#,
        Some(r#"{"minecraft:economy_trade_table": {"use_legacy_price_formula": false}}"#),
        r#"{"minecraft:dweller": {}, "minecraft:behavior.drop_item_for": {"target_range": [6, 6, 6]}, "minecraft:behavior.explore_outskirts": {"max_wait_time": 0.25}, "minecraft:economy_trade_table": {"table": "t", "use_legacy_price_formula": true}}"#,
        Some(r#"{"minecraft:economy_trade_table": {"use_legacy_price_formula": false}}"#),
        false,
    )
}

fn go_home_arrays(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:behavior.go_home": {"on_home": {"event": "a"}, "on_failed": [{"event": "b"}]}}"#,
        Some(r#"{"minecraft:behavior.go_home": {"on_failed": {"event": "c"}}}"#),
        r#"{"minecraft:behavior.go_home": {"on_home": [{"event": "a"}], "on_failed": [{"event": "b"}]}}"#,
        Some(r#"{"minecraft:behavior.go_home": {"on_failed": [{"event": "c"}]}}"#),
        false,
    )
}

fn subsensors(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:entity_sensor": {"sensor_range": 2.5, "event": "x:near", "relative_range": false}}"#,
        None,
        r#"{"minecraft:entity_sensor": {"relative_range": false, "subsensors": [{"event": "x:near", "range": 2.5}]}}"#,
        None,
        false,
    )
}

fn interact_slots(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:interact": {"interactions": [{"equip_item_slot": 2}]}}"#,
        Some(r#"{"minecraft:interact": {"interactions": {"drop_item_slot": 0}}}"#),
        r#"{"minecraft:interact": {"interactions": [{"equip_item_slot": "2"}]}}"#,
        Some(r#"{"minecraft:interact": {"interactions": {"drop_item_slot": "0"}}}"#),
        false,
    )
}

fn looked_at(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:lookat": {"set_target": true, "look_event": "x:e", "look_cooldown": 5}, "minecraft:damage_sensor": {"triggers": {"deals_damage": false}}}"#,
        Some(r#"{"minecraft:lookat": {"set_target": false, "allow_invulnerable": true}}"#),
        r#"{"minecraft:looked_at": {"set_target": "once_and_stop_scanning", "looked_at_event": "x:e", "looked_at_cooldown": 5}, "minecraft:damage_sensor": {"triggers": {"deals_damage": "no"}}, "minecraft:dimension_bound": {}, "minecraft:transient": {}}"#,
        Some(r#"{"minecraft:looked_at": {"set_target": "never"}}"#),
        false,
    )
}

fn leashable_preset(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:leashable": {"soft_distance": 4, "hard_distance": 6, "max_distance": 10, "presets": [{"filter": {}}]}}"#,
        None,
        r#"{"minecraft:leashable": {"on_unleash_interact_only": true, "presets": [{"filter": {}}, {"soft_distance": 4, "hard_distance": 6, "max_distance": 10, "spring_type": "bouncy"}]}}"#,
        None,
        false,
    )
}

fn leashable_preset_defaults(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:leashable": {"can_be_cut": true, "presets": [{}]}}"#,
        None,
        r#"{"minecraft:leashable": {"can_be_cut": true, "can_be_stolen": false, "presets": [{"hard_distance": 6.0, "max_distance": 10.0, "spring_type": "bouncy"}]}}"#,
        None,
        false,
    )
}

fn result_items_and_interval(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:ageable": {"feed_items": "wheat", "transform_to_item": "x"}, "minecraft:breedable": {"breed_items": "wheat", "transform_to_item": "y"}, "minecraft:behavior.nearest_attackable_target": {"attack_interval": 4, "attack_interval_min": 1}}"#,
        None,
        r#"{"minecraft:ageable": {"feed_items": "wheat"}, "minecraft:breedable": {"breed_items": [{"item": "wheat", "result_item": "y"}]}, "minecraft:behavior.nearest_attackable_target": {"attack_interval": {"range_min": 1, "range_max": 4}}}"#,
        None,
        false,
    )
}

fn interact_look_breedable(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:interact": {"interactions": {}}, "minecraft:behavior.look_at_entity": {"max_look_time": 9, "target_distance": 1}, "minecraft:breedable": {"mutation_factor": {}, "breeds_with": {"mate_type": "a", "baby_type": "b"}}}"#,
        None,
        r#"{"minecraft:interact": {"interactions": {"swing": false}}, "minecraft:behavior.look_at_entity": {"look_time": {"min": 2, "max": 9}}, "minecraft:breedable": {"breeds_with": {"a": {}}}, "minecraft:offspring": {"mutation_factor": {}, "offspring_pairs": {"a": "b"}}}"#,
        None,
        false,
    )
}

fn experience_fold(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:experience_reward": {"on_death_array": ["5"], "on_bred": "", "on_bred_array": ["1", "2"]}}"#,
        None,
        r#"{"minecraft:experience_reward": {"on_death": "5", "on_bred": "", "on_bred_array": ["1", "2"]}}"#,
        None,
        false,
    )
}

fn projectile_names(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:projectile": {"should_bounce": true, "on_hit": {"impact_damage": {"semi_random_diff_damage": true}}}}"#,
        Some(r#"{"minecraft:projectile": {"should_bounce": false}}"#),
        r#"{"minecraft:projectile": {"should_bounce": "if_invulnerable", "on_hit": {"impact_damage": {"difficulty_randomization": "additive", "power_multiplier": 2.0}}}}"#,
        Some(r#"{"minecraft:projectile": {"should_bounce": "no"}}"#),
        false,
    )
}

fn shape_migrations(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:behavior.ranged_attack": {"attack_interval_min": 1, "attack_interval_max": 3}, "minecraft:behavior.beg": {"look_time": [2, 4]}, "minecraft:behavior.float_wander": {"float_duration": [0.1, 0.35]}, "minecraft:behavior.stomp_attack": {"on_kill": {"event": "k"}}, "minecraft:pushable_by_entity": {"presets": [{}]}}"#,
        None,
        r#"{"minecraft:behavior.ranged_attack": {"attack_interval": {"min": 1, "max": 3}}, "minecraft:behavior.beg": {"look_time": {"min": 2, "max": 4}}, "minecraft:behavior.float_wander": {"float_duration": {"min": 0.1, "max": 0.35}}, "minecraft:behavior.stomp_attack": {"on_attack": {"event": "k"}}, "minecraft:pushable_by_entity": {"presets": [{"require_collision_overlap": false}]}}"#,
        None,
        false,
    )
}

fn buoyant_movement_type(probe: &Case) -> Result<(), &'static str> {
    expect(
        probe,
        r#"{"minecraft:buoyant": {"simulate_waves": true}}"#,
        Some(r#"{"minecraft:buoyant": {"simulate_waves": false, "base_buoyancy": 1}}"#),
        r#"{"minecraft:buoyant": {"movement_type": "waves"}}"#,
        Some(r#"{"minecraft:buoyant": {"movement_type": "none", "base_buoyancy": 1}}"#),
        false,
    )
}

/// Runs the check of a step on its base.
#[track_caller]
fn check(case: &Case, check: fn(&Case) -> Result<(), &'static str>) {
    check(case).unwrap_or_else(|reason| panic!("{reason}"));
}

#[test]
fn the_step_from_1_12_0_appends_mob_to_every_type_family() {
    check(
        &Case::of::<v1_12_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        type_family_mob,
    );
}

#[test]
fn the_step_from_1_12_0_moves_damage_sensor_entries_into_triggers() {
    check(
        &Case::of::<v1_12_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        damage_sensor_triggers,
    );
}

#[test]
fn the_step_from_1_12_0_turns_hurt_when_wet_into_a_drowning_condition() {
    check(
        &Case::of::<v1_12_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        hurt_when_wet,
    );
}

#[test]
fn the_step_from_1_12_0_turns_fall_damage_into_a_fall_trigger() {
    check(
        &Case::of::<v1_12_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        fall_damage,
    );
}

#[test]
fn the_step_from_1_12_0_moves_interact_into_interactions() {
    check(
        &Case::of::<v1_12_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        interact_interactions,
    );
}

#[test]
fn the_step_from_1_13_0_turns_the_swim_wander_interval_into_a_chance() {
    check(
        &Case::of::<v1_13_0::Entity>(
            r#"{"description": {"identifier": "minecraft:cod"}, "components": {}}"#,
        ),
        swim_wander_interval,
    );
}

#[test]
fn the_step_from_1_13_0_turns_circle_around_anchor_changes_into_adjustment_chances() {
    check(
        &Case::of::<v1_13_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.lay_egg": {}}, "component_groups": {"g": {"minecraft:behavior.stomp_turtle_egg": {}}}}"#,
        ),
        circle_around_anchor_chances,
    );
}

#[test]
fn the_step_from_1_15_0_turns_despawn_into_instant_despawn() {
    check(
        &Case::of::<v1_15_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:breathable": {}, "minecraft:behavior.panic": {}}}"#,
        ),
        instant_despawn,
    );
}

#[test]
fn the_step_from_1_13_0_drops_the_first_attack_interval_of_nearest_attackable_target() {
    check(
        &Case::of::<v1_13_0::Entity>(
            r#"{"description": {"identifier": "minecraft:silverfish"}, "components": {"minecraft:behavior.nearest_attackable_target": {"entity_types": [{}]}}}"#,
        ),
        silverfish_attack_interval,
    );
}

#[test]
fn the_step_from_1_16_0_rewrites_drop_item_for_explore_outskirts_and_trade_tables() {
    check(
        &Case::of::<v1_16_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:dweller": {}}}"#,
        ),
        outskirts_and_trade_rewrites,
    );
}

#[test]
fn the_step_from_1_18_10_wraps_go_home_events_in_arrays() {
    check(
        &Case::of::<v1_18_10::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        go_home_arrays,
    );
}

#[test]
fn the_step_from_1_20_0_moves_the_entity_sensor_into_subsensors() {
    check(
        &Case::of::<v1_20_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        subsensors,
    );
}

#[test]
fn the_step_from_1_20_70_writes_interact_slots_as_strings() {
    check(
        &Case::of::<v1_20_70::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        interact_slots,
    );
}

#[test]
fn the_step_from_1_21_20_turns_lookat_into_looked_at() {
    check(
        &Case::of::<v1_21_20::Entity>(
            r#"{"description": {"identifier": "minecraft:fishing_hook"}, "components": {"minecraft:home": {"restriction_radius": 16}}}"#,
        ),
        looked_at,
    );
}

#[test]
fn the_step_from_1_21_70_moves_leashable_distances_into_a_preset() {
    check(
        &Case::of::<v1_21_70::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:leashable": {}}}"#,
        ),
        leashable_preset,
    );
}

#[test]
fn the_step_from_1_21_89_writes_the_leashable_preset_defaults() {
    check(
        &Case::of::<v1_21_89::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:leashable": {}}}"#,
        ),
        leashable_preset_defaults,
    );
}

#[test]
fn the_step_from_1_21_120_moves_result_items_and_attack_interval_ranges() {
    check(
        &Case::of::<v1_21_120::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {}}"#,
        ),
        result_items_and_interval,
    );
}

#[test]
fn the_step_from_1_21_130_rewrites_interact_look_at_and_breedable() {
    check(
        &Case::of::<v1_21_130::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:jump.dynamic": {}, "minecraft:behavior.aquatic_charge_attack": {}}}"#,
        ),
        interact_look_breedable,
    );
}

#[test]
fn the_step_from_1_21_130_folds_a_single_experience_array_element_into_its_scalar() {
    check(
        &Case::of::<v1_21_130::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:jump.dynamic": {}, "minecraft:behavior.aquatic_charge_attack": {}}}"#,
        ),
        experience_fold,
    );
}

#[test]
fn the_step_from_1_26_30_turns_projectile_flags_into_names() {
    check(
        &Case::of::<v1_26_30::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.melee_attack": {}, "minecraft:pushable_by_entity": {}, "minecraft:projectile": {"on_hit": {"impact_damage": {}}}}}"#,
        ),
        projectile_names,
    );
}

#[test]
fn the_step_from_1_26_30_migrates_the_range_and_event_shapes() {
    check(
        &Case::of::<v1_26_30::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.melee_attack": {}, "minecraft:pushable_by_entity": {}, "minecraft:projectile": {"on_hit": {"impact_damage": {}}}}}"#,
        ),
        shape_migrations,
    );
}

#[test]
fn the_step_from_1_26_0_turns_simulate_waves_into_a_movement_type() {
    check(
        &Case::of::<v1_26_0::Entity>(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:buoyant": {}}}"#,
        ),
        buoyant_movement_type,
    );
}
