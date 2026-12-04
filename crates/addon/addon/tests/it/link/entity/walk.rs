//! What the walk over the entities (`src/pack/link/entity/walk.rs`) gathers no reference of:
//! the members the load checks against the entity itself (its events, properties, `animate`
//! keys and filters; the load's findings are the family's tests, `rules::references` of
//! `bedrock_addon_family_entity_server`), the names only the running game resolves, and,
//! without a rule's families, the members of that rule.

use bedrock_addon::diagnostic::{Diagnostic, Kind, Severity};
use bedrock_addon::load::{Experiment, Experiments, LoadOptions};
use bedrock_addon::pack::StackSet;

use super::super::common::stacks;
use super::{FILE, entity_with, pet};

/// The kinds of a reference finding: a name that resolves to nothing, one that resolves to the
/// wrong thing, and a cycle.
const REFERENCE_KINDS: [Kind; 3] = [
    Kind::UnresolvedReference,
    Kind::InvalidReference,
    Kind::Cycle,
];

/// What a finding says: code, severity, JSON path.
type Told = (&'static str, Severity, String);

fn told(finding: &Diagnostic) -> Told {
    (
        finding.code.id(),
        finding.severity,
        finding.location.json_path.to_string(),
    )
}

/// The reference findings among `findings`.
fn references<'a>(findings: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Told> {
    findings
        .into_iter()
        .filter(|finding| REFERENCE_KINDS.contains(&finding.code.kind()))
        .map(told)
        .collect()
}

/// A world of the one entity file `text`, with the experiments the Brain fixtures need.
fn world(text: &str) -> StackSet {
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::BrainPrototype);
    let options = LoadOptions {
        experiments,
        ..LoadOptions::default()
    };
    stacks(&[(FILE, text)], &[], options)
}

/// The reference findings of the load of the entity of `set`: the registry's and the
/// document's own, each once.
fn load_references(set: &StackSet) -> Vec<Told> {
    let registry = set.behavior.entities_server();
    assert_eq!(
        registry.len(),
        1,
        "the entity loads: {:?}",
        registry.rejected()
    );
    let mut all = references(registry.diagnostics());
    for (_, document) in registry {
        for finding in references(document.diagnostics().iter()) {
            if !all.contains(&finding) {
                all.push(finding);
            }
        }
    }
    all
}

/// Neither the load nor the link pass tells a reference finding for the entity `text`.
fn assert_not_checked(text: &str) {
    let set = world(text);
    assert_eq!(load_references(&set), [], "the load");
    assert_eq!(references(set.link().iter()), [], "the link pass");
}

// ---- triggers ------------------------------------------------------------------------------

/// A trigger whose target is the entity itself (`self`, or no target) names one of the
/// entity's own events, which the load checks; in an event node the trigger is a name or an
/// object.
#[test]
fn the_walk_gathers_no_reference_of_an_event_node_s_trigger_on_self() {
    let text = entity_with(
        "1.26.50",
        "demo:pet",
        "",
        r#", "events": {
            "demo:a": {"trigger": "demo:b"},
            "demo:b": {"sequence": [{"trigger": "demo:none1"}, {"trigger": {"event": "demo:none2", "target": "self"}}, {"trigger": {"event": "demo:none3"}}, {"trigger": {"event": "demo:a"}}]},
            "demo:c": {"randomize": [{"weight": 1, "trigger": {"event": "demo:none4", "target": "other"}}]}
        }"#,
    );
    assert_eq!(references(world(&text).link().iter()), []);
}

/// In components, which the load checks: a typed goal's trigger, the trigger of a component
/// the game reads at run time, one in a component group, and a list of triggers.
#[test]
fn the_walk_gathers_no_reference_of_a_component_s_trigger_on_self() {
    let text = entity_with(
        "1.26.50",
        "demo:pet",
        r#"
        "minecraft:behavior.eat_block": {"priority": 1, "on_eat": {"event": "demo:none1", "target": "self"}},
        "minecraft:timer": {"time": 1, "time_down_event": {"event": "demo:none2"}},
        "minecraft:on_death": {"event": "demo:known", "target": "self"},
        "minecraft:on_hurt": {"event": "demo:none3", "target": "other"},
        "minecraft:behavior.go_home": {"priority": 1, "on_home": [{"event": "demo:known"}, {"event": "demo:none4", "target": "self"}]},
        "minecraft:damage_sensor": {"triggers": [{"on_damage": {"event": "demo:none5", "filters": {"test": "is_family", "value": "x"}}, "deals_damage": "no"}]},
        "minecraft:looked_at": {"looked_at_event": {"event": "demo:none7", "filter": "self"}, "search_radius": 3}"#,
        r#", "component_groups": {"g": {"minecraft:on_target_acquired": {"event": "demo:none6"}}},
            "events": {"demo:known": {}}"#,
    );
    assert_eq!(references(world(&text).link().iter()), []);
}

/// `spawn_egg_interaction.on_spawn` is the event of the entity the egg spawns, as the
/// spawn events of `addrider`, `spawn_entity` and a projectile are: the game resolves it
/// when the entity spawns.
#[test]
fn the_event_a_spawn_egg_interaction_fires_on_the_spawned_entity_is_not_checked() {
    assert_not_checked(&entity_with(
        "1.26.50",
        "demo:pet",
        r#""minecraft:spawn_egg_interaction": {"on_spawn": {"event": "demo:none", "target": "self"}},
           "minecraft:offspring": {"offspring_pairs": {"demo:pet": "demo:pet"}},
           "minecraft:addrider": {"riders": [{"entity_type": "minecraft:pig", "spawn_event": "demo:none"}]}"#,
        "",
    ));
}

/// A trigger whose target is another entity names an event of whatever
/// entity that is when it fires.
#[test]
fn a_trigger_on_another_entity_is_not_checked() {
    assert_not_checked(&entity_with(
        "1.26.50",
        "demo:pet",
        r#""minecraft:on_hurt": {"event": "demo:none", "target": "other"},
           "minecraft:behavior.eat_block": {"priority": 1, "on_eat": {"event": "demo:none", "target": "player"}},
           "minecraft:spawn_entity": {"entities": [{"spawn_entity": "minecraft:pig", "spawn_event": "demo:none"}]},
           "minecraft:addrider": {"riders": [{"entity_type": "minecraft:pig", "spawn_event": "demo:none"}]}"#,
        r#", "events": {"demo:a": {"trigger": {"event": "demo:none", "target": "target"}}}"#,
    ));
}

/// An event a component fires on another entity than its own (the entity a
/// projectile spawns or hits, the entities a spell reaches) is that entity's, whatever the
/// trigger's target says or leaves out.
#[test]
fn an_event_fired_on_a_spawned_hit_or_reached_entity_is_not_checked() {
    assert_not_checked(&entity_with(
        "1.26.50",
        "demo:pet",
        r#""minecraft:projectile": {"on_hit": {
                "spawn_chance": {"first_spawn_chance": 0.125, "first_spawn_count": 1, "spawn_definition": "minecraft:chicken", "spawn_baby": true,
                    "on_spawn": [{"event": "minecraft:hatch_warm", "filters": {"domain": "minecraft:climate_variant", "subject": "other", "test": "enum_property", "value": "warm"}}, {"event": "minecraft:hatch_cold"}]},
                "definition_event": {"affect_target": true, "event_trigger": {"event": "demo:none", "target": "self"}}}},
           "minecraft:behavior.send_event": {"priority": 1, "event_choices": [{"min_activation_range": 0, "max_activation_range": 16, "cooldown_time": 5, "cast_duration": 3, "weight": 3,
                "sequence": [{"event": "wololo"}, {"base_delay": 2, "event": "wololo", "sound_event": "prepare.wololo"}]}]}"#,
        "",
    ));
}

/// The check of triggers is a list of the members that are triggers on the entity itself: an object of the same
/// shape anywhere else in a component is none.
#[test]
fn an_object_shaped_like_a_trigger_in_another_member_is_not_checked() {
    assert_not_checked(&pet(
        r#""minecraft:timer": {"time": 1, "time_down_event": {"event": "demo:known"}, "looping": {"event": "demo:none"}},
           "minecraft:shooter": {"def": "minecraft:arrow", "projectiles": [{"def": "minecraft:arrow", "filters": {"event": "demo:none", "target": "self"}}]}"#,
    ).replace(r#""components""#, r#""events": {"demo:known": {}}, "components""#));
}

// ---- properties ----------------------------------------------------------------------------

/// A `set_property` key names one of the entity's properties, which the load checks.
#[test]
fn the_walk_gathers_no_reference_of_a_set_property_key() {
    let text = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "demo:pet",
        "properties": {"demo:mood": {"type": "enum", "values": ["calm", "wild"], "default": "calm"}, "demo:age": {"type": "int", "range": [0, 5], "default": 0}}},
        "components": {},
        "events": {
            "demo:a": {"set_property": {"demo:mood": "wild", "demo:none1": 1}},
            "demo:b": {"sequence": [{"set_property": {"demo:age": 2}}, {"set_property": {"demo:none2": true}}]}
        }}}"#;
    assert_eq!(references(world(text).link().iter()), []);
}

/// A group or a property named as the argument of a Molang query is the game's to
/// resolve when the expression runs.
#[test]
fn a_group_or_property_named_in_a_molang_query_is_not_checked() {
    assert_not_checked(
        r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "demo:pet",
        "properties": {"demo:big": {"type": "bool", "default": "query.had_component_group('demo:none')"}},
        "animations": {}, "scripts": {"animate": []}},
        "components": {"minecraft:behavior.eat_block": {"priority": 1, "success_chance": "query.property('demo:none') ? 0.1 : 0.2"}},
        "events": {"demo:a": {"set_property": {"demo:big": "query.property('demo:none')"}}}}}"#,
    );
}

// ---- filters -------------------------------------------------------------------------------

/// The values of a filter test (a family, a component, a biome
/// tag) are an open set the game resolves when the test runs.
#[test]
fn the_values_of_a_filter_test_are_not_checked() {
    assert_not_checked(&entity_with(
        "1.26.50",
        "demo:pet",
        r#""minecraft:on_hurt": {"event": "demo:known", "filters": {"any_of": [
            {"test": "is_family", "value": "demo_none"},
            {"test": "has_component", "value": "minecraft:none"},
            {"test": "is_biome", "value": "demo_none"},
            {"test": "has_biome_tag", "value": "demo_none"},
            {"test": "has_tag", "value": "demo_none"}]}}"#,
        r#", "events": {"demo:known": {}}"#,
    ));
}

// ---- what only the running game resolves --------------------------------------------------

/// The sound of `play_sound`, the command of `queue_command` and the block event of
/// `execute_event_on_home_block` are read when the response runs.
#[test]
fn the_sound_command_and_block_event_of_an_event_response_are_not_checked() {
    assert_not_checked(&entity_with(
        "1.26.50",
        "demo:pet",
        "",
        r#", "events": {"demo:a": {"play_sound": {"sound": "demo.none"}, "queue_command": {"command": "no_such_command 1"}, "execute_event_on_home_block": {"event": "demo:none"}}}"#,
    ));
}

/// A mob effect is a name of the game's own table, which no rule holds.
#[test]
fn a_mob_effect_is_not_checked() {
    assert_not_checked(&pet(r#"
        "minecraft:mob_effect": {"mob_effect": "demo_none", "effect_range": 1, "effect_time": 1},
        "minecraft:mob_effect_immunity": {"mob_effects": ["demo_none"]},
        "minecraft:spell_effects": {"add_effects": [{"effect": "demo_none", "duration": 1}], "remove_effects": "demo_none"},
        "minecraft:attack": {"damage": 1, "effect_name": "demo_none", "effect_duration": 1}"#));
}

// ---- the rules a feature set leaves out ----------------------------------------------------

#[cfg(not(all(feature = "animation", feature = "animation_controller")))]
#[test]
fn without_the_animation_features_no_animation_is_told() {
    let text = super::animated_pet(r#""none": "animation.demo.none""#);
    let found = super::super::common::link(&[(FILE, &text)], &[]);
    assert!(super::said_of(&found, "animation").is_empty(), "{found:?}");
}

/// Without the `block_server` feature no block can be known, and nothing is told.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_feature_no_block_is_told() {
    let components = format!(
        r#"{}, "minecraft:trail": {{"block_type": "demo:none"}}, "minecraft:home": {{"home_block_list": ["demo:none"]}}"#,
        super::EAT_PAIRS
    );
    let found = super::super::common::link(&[(FILE, &pet(&components))], &[]);
    assert!(super::said_of(&found, "block").is_empty(), "{found:?}");
}

#[cfg(not(feature = "loot"))]
#[test]
fn without_the_loot_feature_no_loot_table_is_told() {
    let found = super::super::common::link(&[(FILE, &pet(super::LOOT_MEMBERS))], &[]);
    assert!(super::said_of(&found, "loot table").is_empty(), "{found:?}");
}

#[cfg(not(feature = "trade"))]
#[test]
fn without_the_trade_feature_no_trade_table_is_told() {
    let found = super::super::common::link(&[(FILE, &pet(super::TRADE_MEMBERS))], &[]);
    assert!(
        super::said_of(&found, "trade table").is_empty(),
        "{found:?}"
    );
}

#[cfg(not(feature = "item"))]
#[test]
fn without_the_item_feature_no_item_is_told() {
    let found = super::super::common::link(&[(FILE, &pet(super::ITEM_MEMBERS))], &[]);
    assert!(super::said_of(&found, "item").is_empty(), "{found:?}");
}

#[cfg(not(feature = "particle"))]
#[test]
fn without_the_particle_feature_no_particle_is_told() {
    let text = super::particle_pet(
        "demo:none1",
        "demo:none2",
        "demo:none3",
        "demo:none4",
        "demo:none5",
    );
    let found = super::super::common::link(&[(FILE, &text)], &[]);
    assert!(super::said_of(&found, "particle").is_empty(), "{found:?}");
}

#[cfg(not(feature = "poi"))]
#[test]
fn without_the_poi_feature_no_poi_name_is_told() {
    let found = super::super::common::link_with(
        &[(FILE, &super::poi_sensor(&["demo:none"]))],
        &[],
        super::poi_options(),
        bedrock_addon::pack::LinkOptions::default(),
    );
    assert!(super::said_of(&found, "poi type").is_empty(), "{found:?}");
}
