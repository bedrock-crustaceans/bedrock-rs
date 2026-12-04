//! The link tests of the entity group (`src/pack/link/entity/`): one module per rule, gated on
//! the families the rule needs, and `walk` for what the walk over the entities leaves to the
//! load, to the running game, or to a rule a feature set leaves out.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Diagnostics, Phase, Severity};

#[cfg(feature = "entity_server")]
mod walk;

#[cfg(all(
    feature = "entity_server",
    feature = "animation",
    feature = "animation_controller"
))]
mod entity_animation;
#[cfg(all(feature = "entity_server", feature = "block_server"))]
mod entity_block;
#[cfg(feature = "entity_server")]
mod entity_entity;
#[cfg(all(feature = "entity_server", feature = "item"))]
mod entity_item;
#[cfg(all(feature = "entity_server", feature = "loot"))]
mod entity_loot;
#[cfg(all(feature = "entity_server", feature = "particle"))]
mod entity_particle;
#[cfg(all(feature = "entity_server", feature = "poi"))]
mod entity_poi;
#[cfg(all(feature = "entity_server", feature = "trade"))]
mod entity_trade;

#[cfg(all(
    feature = "spawn_rules",
    any(feature = "block_server", feature = "entity_server")
))]
mod spawn_rules;
#[cfg(all(feature = "spawn_rules", feature = "block_server"))]
mod spawn_rules_block;
#[cfg(all(feature = "spawn_rules", feature = "entity_server"))]
mod spawn_rules_entity;

/// The path of the entity file every fixture of this group uses.
pub const FILE: &str = "entities/pet.json";

/// An entity document of format `version` named `id` whose `components` hold `components`
/// (JSON members) and whose payload has the further members `more` (JSON members, each
/// starting with a comma, or empty).
pub fn entity_with(version: &str, id: &str, components: &str, more: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:entity": {{"description": {{"identifier": "{id}"}}, "components": {{{components}}}{more}}}}}"#
    )
}

/// The entity `demo:pet` in the newest format with `components`.
pub fn pet(components: &str) -> String {
    entity_with("1.26.50", "demo:pet", components, "")
}

/// A custom block `id`.
pub fn block(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:block": {{"description": {{"identifier": "{id}"}}, "components": {{}}}}}}"#
    )
}

/// A custom item `id`.
pub fn item(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.30", "minecraft:item": {{"description": {{"identifier": "{id}"}}, "components": {{}}}}}}"#
    )
}

/// What a finding says: the code's name, the severity, the file, the JSON path, the kind and
/// the name as written.
pub type Said = (&'static str, Severity, String, String, &'static str, String);

/// [`Said`] of one finding; it must be a finding of the link phase told at pack `bp 1`.
pub fn said(finding: &Diagnostic) -> Said {
    assert_eq!(finding.phase, Phase::Link, "{finding:?}");
    let pack = finding.location.pack.as_ref().expect("a pack");
    assert_eq!(pack.index(), Some(0), "{finding:?}");
    assert_eq!(pack.id().uuid, uuid::Uuid::from_u128(1), "{finding:?}");
    let (kind, id) = match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => (*kind, id.clone()),
        _ => ("", String::new()),
    };
    (
        finding.code.id(),
        finding.severity,
        finding
            .location
            .path
            .as_ref()
            .map_or_default(|path| path.as_str().to_owned()),
        finding.location.json_path.to_string(),
        kind,
        id,
    )
}

/// [`said`] of every finding about a reference of `kind`.
pub fn said_of(findings: &Diagnostics, kind: &str) -> Vec<Said> {
    findings
        .iter()
        .filter(|finding| {
            matches!(finding.detail.as_deref(), Some(DiagnosticDetail::Reference { kind: k, .. }) if *k == kind)
        })
        .map(said)
        .collect()
}

/// One expected finding in the entity file.
pub fn miss(
    code: &'static str,
    severity: Severity,
    path: &str,
    kind: &'static str,
    id: &str,
) -> Said {
    (
        code,
        severity,
        FILE.to_owned(),
        path.to_owned(),
        kind,
        id.to_owned(),
    )
}

/// An `UnresolvedReference` information in the entity file at `path` below
/// `minecraft:entity`: a miss the game reads without a content-log line.
pub fn unresolved(path: &str, kind: &'static str, id: &str) -> Said {
    miss(
        "core/unresolved_reference",
        Severity::Info,
        &format!("minecraft:entity/{path}"),
        kind,
        id,
    )
}

/// An `UnresolvedReference` kept error in the entity file at `path` below `minecraft:entity`:
/// a miss the game logs at the content log's error level and goes on from. The `kept` flag is asserted by the test.
pub fn kept_unresolved(path: &str, kind: &'static str, id: &str) -> Said {
    miss(
        "core/unresolved_reference_worded",
        Severity::Error,
        &format!("minecraft:entity/{path}"),
        kind,
        id,
    )
}

/// [`kept_unresolved`] for the sites that raise the plain definition: a kept error without
/// the game's own sentence.
pub fn kept_unresolved_plain(path: &str, kind: &'static str, id: &str) -> Said {
    miss(
        "core/unresolved_reference",
        Severity::Error,
        &format!("minecraft:entity/{path}"),
        kind,
        id,
    )
}

/// The entity `demo:pet` whose `description.animations` holds `animations` and which plays
/// `walk`.
pub fn animated_pet(animations: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.50", "minecraft:entity": {{"description": {{"identifier": "demo:pet", "animations": {{{animations}}}, "scripts": {{"animate": ["walk"]}}}}, "components": {{}}}}}}"#
    )
}

/// An `eat_block` goal of three pairs: a pair of the game's blocks, a pair whose replacement
/// nothing defines, and one whose eaten block nothing defines.
pub const EAT_PAIRS: &str = r#""minecraft:behavior.eat_block": {"eat_and_replace_block_pairs": [
    {"eat_block": "grass_block", "replace_block": "dirt"},
    {"eat_block": "demo:lamp", "replace_block": "demo:nothing"},
    {"eat_block": "demo:none", "replace_block": "air"}]}"#;

/// The members that name an item, over the kinds there are (a component the game reads at run
/// time, a typed component, a typed goal), each naming an item nothing defines.
pub const ITEM_MEMBERS: &str = r#"
    "minecraft:ageable": {"feed_items": ["demo:none1", {"item": "demo:none2", "result_item": "demo:none3"}], "drop_items": ["demo:none4"]},
    "minecraft:breedable": {"breed_items": ["demo:none6"]},
    "minecraft:tameable": {"tame_items": ["demo:none7"]},
    "minecraft:healable": {"items": [{"item": "demo:none8", "heal_amount": 1}]},
    "minecraft:giveable": {"triggers": {"items": ["demo:none9"]}},
    "minecraft:equippable": {"slots": [{"slot": 0, "item": "demo:none10", "accepted_items": ["demo:none11"]}]},
    "minecraft:shareables": {"items": [{"item": "demo:none12", "craft_into": "demo:none13"}]},
    "minecraft:bribeable": {"bribe_items": ["demo:none14"]},
    "minecraft:boostable": {"boost_items": [{"item": "demo:none15", "replace_item": "demo:none16"}]},
    "minecraft:item_controllable": {"control_items": "demo:none17"},
    "minecraft:trusting": {"trust_items": ["demo:none18"]},
    "minecraft:spawn_entity": {"entities": [{"spawn_item": "demo:none19"}]},
    "minecraft:equip_item": {"excluded_items": [{"item": "demo:none20"}]},
    "minecraft:tamemount": {"feed_items": [{"item": "demo:none21", "temper_mod": 1}], "auto_reject_items": [{"item": "demo:none22"}]},
    "minecraft:interact": {"interactions": [{"transform_to_item": "demo:none23"}]},
    "minecraft:behavior.beg": {"priority": 1, "items": ["demo:none24"]},
    "minecraft:behavior.snacking": {"priority": 1, "items": [{"name": "demo:none25"}]},
    "minecraft:behavior.pickup_items": {"priority": 1, "excluded_items": ["demo:none26"]},
    "minecraft:behavior.tempt": {"priority": 1, "items": ["demo:none27"]},
    "minecraft:behavior.charge_held_item": {"priority": 1, "items": ["demo:none28"]}
"#;

/// Every member that names a loot table, each naming a table nothing defines.
pub const LOOT_MEMBERS: &str = r#"
    "minecraft:loot": {"table": "loot_tables/none1.json"},
    "minecraft:equipment": {"table": "loot_tables/none2.json"},
    "minecraft:barter": {"barter_table": "loot_tables/none3.json", "cooldown_after_being_attacked": 1},
    "minecraft:interact": {"interactions": [
        {"add_items": {"table": "loot_tables/none4.json"}},
        {"spawn_items": {"table": "loot_tables/none5.json"}}]},
    "minecraft:behavior.drop_item_for": {"priority": 1, "loot_table": "loot_tables/none6.json"},
    "minecraft:behavior.eat_mob": {"priority": 1, "loot_table": "loot_tables/none7.json"},
    "minecraft:behavior.sneeze": {"priority": 1, "loot_table": "loot_tables/none8.json"},
    "minecraft:behavior.random_search_and_dig": {"priority": 1, "item_table": "loot_tables/none9.json"}
"#;

/// Both members that name a trade table, each naming a table nothing defines.
pub const TRADE_MEMBERS: &str = r#"
    "minecraft:trade_table": {"table": "trading/none1.json", "display_name": "x"},
    "minecraft:economy_trade_table": {"table": "trading/economy_trades/none2.json", "display_name": "y"}
"#;

/// The entity `demo:pet` whose members name a particle each: `explode.particle_effect`,
/// `projectile.particle`, the `particle_type` of `projectile.on_hit` and of an interaction,
/// and an event's `emit_particle`.
pub fn particle_pet(
    explode: &str,
    projectile: &str,
    on_hit: &str,
    interact: &str,
    event: &str,
) -> String {
    entity_with(
        "1.26.50",
        "demo:pet",
        &format!(
            r#""minecraft:explode": {{"particle_effect": "{explode}"}},
            "minecraft:projectile": {{"particle": "{projectile}", "on_hit": {{"particle_on_hit": {{"particle_type": "{on_hit}"}}}}}},
            "minecraft:interact": {{"interactions": [{{"particle_on_start": {{"particle_type": "{interact}"}}}}]}}"#
        ),
        &format!(
            r#", "events": {{"demo:puff": {{"sequence": [{{"emit_particle": {{"particle": "{event}"}}}}]}}}}"#
        ),
    )
}

/// The load options of the POI fixtures: POI documents and the Brain components.
pub fn poi_options() -> bedrock_addon::load::LoadOptions {
    use bedrock_addon::load::{Experiment, Experiments, LoadOptions};
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::Poi);
    experiments.insert(Experiment::BrainPrototype);
    LoadOptions {
        experiments,
        ..LoadOptions::default()
    }
}

/// The entity `demo:pet` with a Brain sensor that looks for each POI of `names`.
pub fn poi_sensor(names: &[&str]) -> String {
    let entries: Vec<String> = names
        .iter()
        .map(|name| {
            format!(r#"{{"name": "find", "poi_name": "{name}", "found_poi_memory": "demo:found"}}"#)
        })
        .collect();
    pet(&format!(
        r#""minecraft:memory_sensor.find_nearest_poi": {{"sensor_entries": [{}]}}"#,
        entries.join(", ")
    ))
}

/// The path of the spawn rules file every spawn fixture uses.
pub const RULES: &str = "spawn_rules/pet.json";

/// Spawn rules of the 1.8.0 shape for `id` with the JSON members `condition` in one condition.
pub fn spawn_rules(id: &str, condition: &str) -> String {
    format!(
        r#"{{"format_version": "1.8.0", "minecraft:spawn_rules": {{"description": {{"identifier": "{id}", "population_control": "animal"}}, "conditions": [{{"minecraft:weight": {{"default": 1}}{condition}}}]}}}}"#
    )
}

/// One expected finding in the spawn rules file at `path` below `minecraft:spawn_rules`: the
/// game words its errors, an information is ours.
pub fn spawn_miss(path: &str, severity: Severity, kind: &'static str, id: &str) -> Said {
    (
        if severity == Severity::Info {
            "core/unresolved_reference"
        } else {
            "core/unresolved_reference_worded"
        },
        severity,
        RULES.to_owned(),
        format!("minecraft:spawn_rules/{path}"),
        kind,
        id.to_owned(),
    )
}

/// The block filters of a condition, naming the game's block, a pack's block (`demo:lamp`)
/// and blocks nothing defines.
pub const BLOCK_FILTERS: &str = r#",
    "minecraft:spawns_on_block_filter": ["minecraft:grass_block", "demo:lamp", "demo:none1", {"name": "demo:none2"}, {"tags": "query.any_tag('demo:none')"}],
    "minecraft:spawns_on_block_prevented_filter": "demo:none3",
    "minecraft:spawns_above_block_filter": {"blocks": ["demo:none4", "stone"], "distance": 2}"#;

/// The entities of a condition: permutations naming an entity nothing defines, a game's
/// entity with an event, the pack's entity and none, and a delay's identifier.
pub const PERMUTED_ENTITIES: &str = r#",
    "minecraft:permute_type": [{"weight": 1, "entity_type": "demo:none1"}, {"weight": 1, "entity_type": "minecraft:zombie<minecraft:as_baby>"}, {"weight": 1, "entity_type": "demo:pet"}, {"weight": 1}],
    "minecraft:delay_filter": {"min": 1, "max": 2, "identifier": "demo:none2", "spawn_chance": 1}"#;

/// A condition list of the 1.8.0 shape whose reader leaves an element out: a condition and a
/// permutation that are no objects, a block descriptor the reader refuses.
pub const LEFT_OUT: &str = r#"{"description": {"identifier": "minecraft:pig", "population_control": "animal"}, "conditions": [7, {
    "minecraft:spawns_on_block_filter": [7, "demo:none1", {"tags": 3}, {"name": "demo:none2"}],
    "minecraft:spawns_on_block_prevented_filter": [{"tags": 3}, "demo:none3"],
    "minecraft:spawns_above_block_filter": {"blocks": [7, "demo:none4"]},
    "minecraft:permute_type": [7, {"weight": 1, "entity_type": "demo:none5"}]}]}"#;
