//! The entities a loot table names (`src/pack/link/content/loot_entity.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::loot::*;
use super::common::{NO_LINTS, entity, one, said, said_of, text};
use crate::link::common::hosted;

const KINDS: [&str; 1] = ["entity"];

fn naming(entity: &str) -> String {
    format!(
        r#"{{"pools": [{{"rolls": 1, "conditions": [
        {{"condition": "killed_by_entity", "entity_type": "{entity}"}},
        {{"condition": "entity_killed", "entity_type": "{entity}"}},
        {{"condition": "damaged_by_entity", "entity_type": "{entity}"}},
        {{"condition": "passenger_of_entity", "entity_type": "{entity}"}}],
        "entries": [{{"type": "item", "name": "minecraft:stick", "functions": [{{"function": "set_actor_id", "id": "{entity}"}}]}}]}}]}}"#
    )
}

#[test]
fn an_entity_of_the_stack_or_of_the_game_resolves() {
    let pet = ("entities/pet.json", &*entity("demo:pet"));
    for name in ["demo:pet", "minecraft:pig", "pig"] {
        let found = link(&[(FILE, &naming(name)), pet]);
        assert_eq!(said(&found, &KINDS), [], "{name}");
    }
}

#[test]
fn an_entity_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("entity", "host:mob")]);
    let found = linked(&[(FILE, &naming("host:mob"))], host, LinkOptions::default());
    assert_eq!(said(&found, &KINDS), []);
}

/// The identifier of the game's `pillager_patrol` spawn rules and of their delays is no entity:
/// outside spawn rules it is told like any name.
#[test]
fn the_identifier_of_the_game_s_patrol_spawn_rules_is_no_entity() {
    for name in [
        "minecraft:pillager_patrol",
        "minecraft:pillager_patrol_hard",
    ] {
        let found = link(&[(FILE, &naming(name))]);
        assert_eq!(said(&found, &KINDS), nobody_at_each_member(name), "{name}");
    }
}

/// The informations of [`naming`] `name`, at each member that names it.
fn nobody_at_each_member(name: &str) -> Vec<super::common::Said> {
    [
        "pools/0/conditions/0/entity_type",
        "pools/0/conditions/1/entity_type",
        "pools/0/conditions/2/entity_type",
        "pools/0/conditions/3/entity_type",
        "pools/0/entries/0/functions/0/id",
    ]
    .into_iter()
    .map(|path| {
        one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            path,
            "entity",
            name,
        )
    })
    .collect()
}

#[test]
fn an_entity_nothing_defines_is_an_information_at_each_member_that_names_it() {
    let found = link(&[(FILE, &naming("demo:nobody"))]);
    let expected: Vec<_> = [
        "pools/0/conditions/0/entity_type",
        "pools/0/conditions/1/entity_type",
        "pools/0/conditions/2/entity_type",
        "pools/0/conditions/3/entity_type",
        "pools/0/entries/0/functions/0/id",
    ]
    .into_iter()
    .map(|path| {
        one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            path,
            "entity",
            "demo:nobody",
        )
    })
    .collect();
    assert_eq!(said(&found, &KINDS), expected, "{found:#?}");
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "entity")
        .unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
    assert_eq!(text(finding), None);
}

#[test]
fn an_entity_nothing_defines_is_a_lint_left_out_without_the_lints() {
    let found = linked(
        &[(FILE, &naming("demo:nobody"))],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(said(&found, &KINDS), []);
}

/// An entity named behind elements the reader leaves out, in the conditions of a pool, of an
/// entry and of a function: every index of the path is the file's.
#[test]
fn a_condition_behind_elements_the_reader_leaves_out_is_at_the_indices_of_the_file() {
    let found = link(&[(FILE, LEFT_OUT)]);
    assert_eq!(
        paths(&found, &["entity"]),
        [
            "pools/1/conditions/1/entity_type",
            "pools/1/entries/2/conditions/1/entity_type",
            "pools/1/entries/3/functions/2/conditions/1/entity_type",
        ],
        "{found:#?}"
    );
}
