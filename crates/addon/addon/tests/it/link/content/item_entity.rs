//! The entities an item places or shoots (`src/pack/link/content/item_entity.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::item::*;
use super::common::{NO_LINTS, entity, one, said, said_of, text};
use crate::link::common::hosted;

const KINDS: [&str; 1] = ["entity"];

fn placing(entity: &str, projectile: &str) -> String {
    wand(&format!(
        r#""minecraft:entity_placer": {{"entity": "{entity}"}}, "minecraft:projectile": {{"projectile_entity": "{projectile}"}}"#
    ))
}

#[test]
fn an_entity_of_the_stack_or_of_the_game_resolves_with_or_without_an_event() {
    let pet = ("entities/pet.json", &*entity("demo:pet"));
    for (placed, shot) in [
        ("demo:pet", "minecraft:arrow"),
        ("demo:pet<demo:born>", "minecraft:arrow<minecraft:any>"),
        ("minecraft:pig", "arrow"),
    ] {
        let found = link(&[(FILE, &placing(placed, shot)), pet], &[]);
        assert_eq!(said(&found, &KINDS), [], "{placed} {shot}");
    }
}

#[test]
fn an_entity_the_host_says_the_game_has_resolves_with_or_without_an_event() {
    let host = hosted(&[("entity", "host:mob")]);
    let found = linked(
        &[(FILE, &placing("host:mob", "host:mob<host:event>"))],
        &[],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &KINDS), []);
}

/// The identifier of the game's `pillager_patrol` spawn rules is no entity an item can place.
#[test]
fn the_identifier_of_the_game_s_patrol_spawn_rules_is_no_entity() {
    let found = linked(
        &[(
            FILE,
            &placing(
                "minecraft:pillager_patrol",
                "minecraft:pillager_patrol_easy",
            ),
        )],
        &[],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(
        said(&found, &KINDS),
        [
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:entity_placer/entity"),
                "entity",
                "minecraft:pillager_patrol"
            ),
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:projectile/projectile_entity"),
                "entity",
                "minecraft:pillager_patrol_easy"
            ),
        ]
    );
}

#[test]
fn an_entity_nothing_defines_is_an_error_at_the_member_that_names_it() {
    let found = linked(
        &[(FILE, &placing("demo:nobody<demo:born>", "demo:no_arrow"))],
        &[],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(
        said(&found, &KINDS),
        [
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:entity_placer/entity"),
                "entity",
                "demo:nobody<demo:born>"
            ),
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:projectile/projectile_entity"),
                "entity",
                "demo:no_arrow"
            ),
        ]
    );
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
    // The game's line names the entity without its event.
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "-> components -> minecraft:entity_placer -> entity:  Missing referenced asset demo:nobody"
        )
    );
}
