//! The conditions of spawn rules and raid spawn groups the spawn rules walk: the place in its
//! file of each member, the spawn groups beside the spawn rules, what the walk leaves to the
//! load and to the running game, and, without a rule's families, the members of that rule.

#![allow(unused_imports, reason = "each feature set compiles part of the tests")]

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Kind, Phase, Severity};
use bedrock_addon::load::{AppData, Experiment, Experiments, LoadOptions};
use bedrock_addon::storage::PackPath;

use super::super::common::{behavior_pack, link, stacks, stacks_of};
use super::{LEFT_OUT, RULES, said_of, spawn_miss as at, spawn_rules as rules};

/// What a reference finding says: code, severity, JSON path.
type Told = (&'static str, Severity, String);

/// The reference findings among `findings`: a name that resolves to nothing, one that resolves
/// to the wrong thing, and a cycle.
fn references<'a>(findings: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Told> {
    findings
        .into_iter()
        .filter(|finding| {
            [
                Kind::UnresolvedReference,
                Kind::InvalidReference,
                Kind::Cycle,
            ]
            .contains(&finding.code.kind())
        })
        .map(|finding| {
            (
                finding.code.id(),
                finding.severity,
                finding.location.json_path.to_string(),
            )
        })
        .collect()
}

/// The load options of a world whose app data has the one raid spawn group `text`.
fn with_spawn_group(text: String) -> LoadOptions {
    let app_data = AppData::from_files([(
        PackPath::new("definitions/spawn_groups/raid.json").expect("a path"),
        text.into_bytes(),
    )]);
    LoadOptions {
        app_data: Some(app_data),
        ..LoadOptions::default()
    }
}

/// The block filters and the permutations of a raid spawn group of the app data: the same members, told at the group's
/// file.
#[cfg(all(
    feature = "spawn_groups",
    feature = "entity_server",
    feature = "block_server"
))]
#[test]
fn a_spawn_group_is_checked_like_spawn_rules() {
    let group = r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "minecraft:raid_group_1"}, "conditions": [{
        "minecraft:spawns_on_block_filter": ["demo:none1", "stone"],
        "minecraft:permute_type": [{"weight": 1, "entity_type": "demo:none2"}, {"weight": 1, "entity_type": "minecraft:pillager"}],
        "minecraft:delay_filter": {"min": 1, "max": 2, "identifier": "demo:none3", "spawn_chance": 1}}]}}"#;
    let set = stacks_of(
        vec![behavior_pack(1, &[])],
        Vec::new(),
        with_spawn_group(group.to_owned()),
    );
    let found = set.link();
    let told: Vec<_> = found
        .iter()
        .filter_map(|finding| {
            assert_eq!(finding.phase, Phase::Link);
            let Some(DiagnosticDetail::Reference { kind, id, .. }) = finding.detail.as_deref()
            else {
                return None;
            };
            Some((
                finding.code.id(),
                finding.severity,
                finding.location.path.as_ref()?.as_str().to_owned(),
                finding.location.json_path.to_string(),
                *kind,
                id.clone(),
            ))
        })
        .collect();
    let g = |path: &str, kind: &'static str, id: &str| {
        // The game's link pass holds a block filter and a permutation; the delay's identifier is no reference of its, nor one the game looks up
        // with a line: an information.
        let severity = if path.starts_with("delay_filter") {
            Severity::Info
        } else {
            Severity::Error
        };
        (
            if severity == Severity::Info {
                "core/unresolved_reference"
            } else {
                "core/unresolved_reference_worded"
            },
            severity,
            "definitions/spawn_groups/raid.json".to_owned(),
            format!("minecraft:spawn_groups/conditions/0/minecraft:{path}"),
            kind,
            id.to_owned(),
        )
    };
    assert_eq!(
        told,
        [
            g("spawns_on_block_filter/0", "block", "demo:none1"),
            g("permute_type/0/entity_type", "entity", "demo:none2"),
            g("delay_filter/identifier", "entity", "demo:none3"),
        ]
    );
}

/// A block or an entity behind an element the reader of the 1.8.0 shape leaves out (a condition or a
/// permutation that is no object, a block descriptor it refuses): the index is the file's,
/// at every level.
#[cfg(all(feature = "entity_server", feature = "block_server"))]
#[test]
fn a_member_behind_an_element_the_reader_leaves_out_is_at_the_index_of_the_file() {
    let text = format!(r#"{{"format_version": "1.8.0", "minecraft:spawn_rules": {LEFT_OUT}}}"#);
    let found = link(&[(RULES, &text)], &[]);
    let c = "conditions/1/minecraft:";
    let w = |path: &str, kind: &'static str, id: &str| {
        at(&format!("{c}{path}"), Severity::Error, kind, id)
    };
    assert_eq!(
        said_of(&found, "block"),
        [
            w("spawns_on_block_filter/1", "block", "demo:none1"),
            w("spawns_on_block_filter/3/name", "block", "demo:none2"),
            w("spawns_on_block_prevented_filter/1", "block", "demo:none3"),
            w("spawns_above_block_filter/blocks/1", "block", "demo:none4"),
        ],
        "{found:#?}"
    );
    assert_eq!(
        said_of(&found, "entity"),
        [w("permute_type/1/entity_type", "entity", "demo:none5")]
    );
}

/// The same for a raid spawn group of the app data.
#[cfg(all(
    feature = "spawn_groups",
    feature = "entity_server",
    feature = "block_server"
))]
#[test]
fn a_member_of_a_spawn_group_behind_an_element_left_out_is_at_the_index_of_the_file() {
    let group = format!(r#"{{"format_version": "1.11.0", "minecraft:spawn_groups": {LEFT_OUT}}}"#)
        .replace("minecraft:pig", "minecraft:raid_group_1");
    let set = stacks_of(
        vec![behavior_pack(1, &[])],
        Vec::new(),
        with_spawn_group(group),
    );
    let found = set.link();
    let told: Vec<Told> = found
        .iter()
        .filter(|finding| {
            matches!(
                finding.detail.as_deref(),
                Some(DiagnosticDetail::Reference { .. })
            )
        })
        .map(|finding| {
            (
                finding.code.id(),
                finding.severity,
                finding.location.json_path.to_string(),
            )
        })
        .collect();
    let c = "minecraft:spawn_groups/conditions/1/minecraft:";
    let error = |path: &str| {
        (
            "core/unresolved_reference_worded",
            Severity::Error,
            format!("{c}{path}"),
        )
    };
    assert_eq!(
        told,
        [
            error("spawns_on_block_filter/1"),
            error("spawns_on_block_filter/3/name"),
            error("spawns_on_block_prevented_filter/1"),
            error("spawns_above_block_filter/blocks/1"),
            error("permute_type/1/entity_type"),
        ],
        "{found:#?}"
    );
}

/// The events of a herd and the mob event of a filter are read when the entity spawns.
#[test]
fn the_events_of_spawn_rules_are_not_checked() {
    let rules = r#"{"format_version": "1.8.0", "minecraft:spawn_rules": {"description": {"identifier": "minecraft:pig", "population_control": "animal"}, "conditions": [{"minecraft:weight": {"default": 1},
        "minecraft:herd": {"min_size": 1, "max_size": 2, "event": "demo:none", "event_skip_count": 1, "initial_event": "demo:none", "initial_event_count": 1},
        "minecraft:mob_event_filter": {"event": "demo:none"}}]}}"#;
    let set = stacks(
        &[("spawn_rules/pig.json", rules)],
        &[],
        LoadOptions::default(),
    );
    let registry = set.behavior.spawn_rules();
    assert_eq!(registry.len(), 1);
    assert_eq!(references(registry.diagnostics()), []);
    assert_eq!(references(set.link().iter()), []);
}

/// A placement name is the load's: it is one of the game's registries, which only a script
/// extends, at start-up, with a name it computes; nothing on a stack registers one, so the
/// link pass has nothing to resolve it against and adds no finding.
#[test]
fn an_unregistered_placement_name_is_the_load_s_warning_and_the_pass_adds_none() {
    let rules = r#"{"format_version": "1.21.60", "minecraft:spawn_rules": {"description": {"identifier": "minecraft:pig"},
        "placement": {"type": "demo:registered_by_script", "spawn_predicate": "minecraft:animal", "heightmap": "motion_blocking"},
        "conditions": [{"weight": 1}]}}"#;
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::SimplifiedSpawnRules);
    let options = LoadOptions {
        experiments,
        ..LoadOptions::default()
    };
    let script = "import { system } from '@minecraft/server';\nsystem.beforeEvents.startup.subscribe((e) => { e.registerEntitySpawnCallback('demo:registered_by_script', () => true); });\n";
    let set = stacks(
        &[("spawn_rules/pig.json", rules), ("scripts/main.js", script)],
        &[],
        options,
    );
    let registry = set.behavior.spawn_rules();
    let mut load = references(registry.diagnostics());
    for (_, document) in registry {
        for finding in references(document.diagnostics().iter()) {
            if !load.contains(&finding) {
                load.push(finding);
            }
        }
    }
    assert_eq!(
        load,
        [
            (
                "spawn_rules/placement_type",
                Severity::Warning,
                "minecraft:spawn_rules/placement/type".to_owned()
            ),
            (
                "spawn_rules/placement_heightmap",
                Severity::Warning,
                "minecraft:spawn_rules/placement/heightmap".to_owned()
            ),
        ]
    );
    assert_eq!(references(set.link().iter()), []);
}

/// The identifier of a spawn group is an entity name or a raid group, which the game
/// looks up when a raid asks for it.
#[cfg(feature = "spawn_groups")]
#[test]
fn the_identifier_of_a_spawn_group_is_not_checked() {
    let group = r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "demo:no_such_entity_or_raid_group"}, "conditions": [{"minecraft:herd": {"min_size": 1, "max_size": 1}}]}}"#;
    let set = stacks(&[], &[], with_spawn_group(group.to_owned()));
    let registry = set.behavior.spawn_groups();
    assert_eq!(registry.len(), 1);
    assert_eq!(references(registry.diagnostics()), []);
    assert_eq!(references(set.link().iter()), []);
}

#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_feature_no_block_filter_is_told() {
    let found = link(
        &[(RULES, &rules("minecraft:pig", super::BLOCK_FILTERS))],
        &[],
    );
    assert!(said_of(&found, "block").is_empty(), "{found:?}");
}

#[cfg(not(feature = "entity_server"))]
#[test]
fn without_the_entity_feature_no_entity_of_spawn_rules_is_told() {
    let found = link(
        &[(RULES, &rules("demo:ghost", super::PERMUTED_ENTITIES))],
        &[],
    );
    assert!(said_of(&found, "entity").is_empty(), "{found:?}");
}
