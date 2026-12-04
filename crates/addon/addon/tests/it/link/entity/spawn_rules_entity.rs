//! The entities spawn rules name, and the entity spawn rules are for.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::{Experiment, Experiments, LoadOptions};
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::{
    PERMUTED_ENTITIES, RULES, Said, entity_with, said_of, spawn_miss as at, spawn_rules as rules,
};

/// A delay's identifier is a key of the delay, not a reference the game's validator holds and
/// not one the game looks up with a line: an information of ours.
#[test]
fn a_permuted_entity_nothing_defines_is_an_error_and_a_delayed_one_an_information() {
    let found = link(
        &[
            (RULES, &rules("demo:pet", PERMUTED_ENTITIES)),
            (
                "entities/pet.json",
                &entity_with("1.26.50", "demo:pet", "", ""),
            ),
        ],
        &[],
    );
    assert_eq!(
        said_of(&found, "entity"),
        [
            at(
                "conditions/0/minecraft:permute_type/0/entity_type",
                Severity::Error,
                "entity",
                "demo:none1"
            ),
            at(
                "conditions/0/minecraft:delay_filter/identifier",
                Severity::Info,
                "entity",
                "demo:none2"
            ),
        ]
    );
}

/// The single-object form of `permute_type`, and a host that answers for the game.
#[test]
fn a_host_answers_for_the_game_s_entity_of_a_single_permutation() {
    let text = rules(
        "minecraft:pig",
        r#", "minecraft:permute_type": {"weight": 1, "entity_type": "minecraft:cow"}"#,
    );
    let files = [(RULES, &*text)];
    assert!(said_of(&link(&files, &[]), "entity").is_empty());
    let found = link_with(
        &files,
        &[],
        hosted(&[("entity", "minecraft:pig")]),
        LinkOptions::default(),
    );
    assert_eq!(
        said_of(&found, "entity"),
        [at(
            "conditions/0/minecraft:permute_type/entity_type",
            Severity::Error,
            "entity",
            "minecraft:cow"
        )]
    );
}

/// Simplified spawn rules (the experiment on, format 1.21.60) name entities in
/// `permute_types`.
#[test]
fn the_permute_types_of_simplified_spawn_rules_are_checked() {
    let text = r#"{"format_version": "1.21.60", "minecraft:spawn_rules": {"description": {"identifier": "minecraft:pig"}, "conditions": [{"weight": 1, "permute_types": [{"weight": 1, "entity_type": "minecraft:cow"}, {"weight": 1, "entity_type": "demo:none"}]}]}}"#;
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::SimplifiedSpawnRules);
    let options = LoadOptions {
        experiments,
        ..LoadOptions::default()
    };
    let found = link_with(&[(RULES, text)], &[], options, LinkOptions::default());
    assert_eq!(
        said_of(&found, "entity"),
        [at(
            "conditions/0/permute_types/1/entity_type",
            Severity::Error,
            "entity",
            "demo:none"
        )],
        "{found:?}"
    );
}

/// The spawn rules of [`spawn_rules_for_an_entity_nothing_defines_are_an_information`]:
/// for an entity nothing defines, for the pack's entity and for one of the game's.
fn spawn_rules_of_three_entities() -> Vec<(&'static str, String)> {
    vec![
        (RULES, rules("demo:ghost", "")),
        ("spawn_rules/own.json", rules("demo:pet", "")),
        ("spawn_rules/pig.json", rules("minecraft:pig", "")),
        (
            "entities/pet.json",
            entity_with("1.26.50", "demo:pet", "", ""),
        ),
    ]
}

/// Spawn rules for an entity nothing defines are kept by the game, which checks only
/// that the file has an identifier: a lint.
#[test]
fn spawn_rules_for_an_entity_nothing_defines_are_an_information() {
    let files = spawn_rules_of_three_entities();
    let files: Vec<_> = files.iter().map(|(path, text)| (*path, &**text)).collect();
    let found = link(&files, &[]);
    assert_eq!(
        said_of(&found, "entity"),
        [at(
            "description/identifier",
            Severity::Info,
            "entity",
            "demo:ghost"
        )]
    );
}

/// The entity of spawn rules is a lint: without the lints nothing of it is told.
#[test]
fn without_the_lints_no_spawn_rules_entity_is_told() {
    let files = spawn_rules_of_three_entities();
    let files: Vec<_> = files.iter().map(|(path, text)| (*path, &**text)).collect();
    let quiet = link_with(
        &files,
        &[],
        LoadOptions::default(),
        LinkOptions {
            lints: false,
            ..Default::default()
        },
    );
    assert!(quiet.is_empty(), "{quiet:?}");
}

/// With a host the game's entities are the host's.
#[test]
fn a_host_answers_for_the_game_s_entities_spawn_rules_are_for() {
    let files = spawn_rules_of_three_entities();
    let files: Vec<_> = files.iter().map(|(path, text)| (*path, &**text)).collect();
    let hosted = link_with(
        &files,
        &[],
        hosted(&[("entity", "demo:ghost")]),
        LinkOptions::default(),
    );
    assert_eq!(
        said_of(&hosted, "entity"),
        [at(
            "description/identifier",
            Severity::Info,
            "entity",
            "minecraft:pig"
        )
        .with_file("spawn_rules/pig.json")]
    );
}

/// An entity without spawn rules, and one without a client entity, is
/// nothing this group tells (a client entity without an entity is the visual group's).
#[test]
fn an_entity_without_spawn_rules_or_an_entity_client_is_not_told() {
    let found = link(
        &[(
            "entities/pet.json",
            &entity_with("1.26.50", "demo:pet", "", ""),
        )],
        &[],
    );
    assert!(found.is_empty(), "{found:?}");
}

/// A finding at another file.
trait WithFile {
    fn with_file(self, file: &str) -> Self;
}

impl WithFile for Said {
    fn with_file(mut self, file: &str) -> Self {
        file.clone_into(&mut self.2);
        self
    }
}

/// The game's own spawn rules are for `minecraft:pillager_patrol`, delayed by
/// `minecraft:pillager_patrol_easy`, `_normal` or `_hard`: names of the game's own files
/// resolve.
#[test]
fn the_patrol_names_of_the_game_s_own_spawn_rules_resolve() {
    for delay in [
        "minecraft:pillager_patrol_easy",
        "minecraft:pillager_patrol_normal",
        "minecraft:pillager_patrol_hard",
    ] {
        let text = rules(
            "minecraft:pillager_patrol",
            &format!(
                r#", "minecraft:delay_filter": {{"min": 1, "max": 2, "identifier": "{delay}", "spawn_chance": 1}}"#
            ),
        );
        let found = link(&[(RULES, &text)], &[]);
        assert!(found.is_empty(), "{delay}: {found:?}");
    }
}

/// The patrol names are the identifier of the game's spawn rules and
/// of their delays, not actors: in the two members the game's files write them they are let
/// through, and as the entity a rule permutes to they are told like any name.
#[test]
fn a_patrol_name_is_no_entity_a_spawn_rule_permutes_to() {
    let text = rules(
        "minecraft:pillager_patrol",
        r#", "minecraft:permute_type": [{"weight": 1, "entity_type": "minecraft:pillager_patrol_hard"}, {"weight": 1, "entity_type": "minecraft:pig"}]"#,
    );
    let found = link(&[(RULES, &text)], &[]);
    assert_eq!(
        said_of(&found, "entity"),
        [at(
            "conditions/0/minecraft:permute_type/0/entity_type",
            Severity::Error,
            "entity",
            "minecraft:pillager_patrol_hard"
        )]
    );
    assert_eq!(
        super::super::common::unresolved(&found).len(),
        1,
        "{found:?}"
    );
}
