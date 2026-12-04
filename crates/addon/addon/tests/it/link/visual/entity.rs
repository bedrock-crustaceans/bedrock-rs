//! A client entity draws an entity, one of a behaviour pack or one of the game's
//! (`src/pack/link/visual/entity.rs`).

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{game_link_with as link_with, hosted};
use super::common::*;

/// What linking says about a client entity `id` in a world whose behaviour pack defines
/// `demo:ghost`.
fn identified(id: &str, load: LoadOptions, lints: bool) -> Vec<Told> {
    let behavior = entity("demo:ghost");
    let text = entity_client(id, "");
    let found = link_with(
        &[("entities/ghost.json", &behavior)],
        &[(GHOST, &text)],
        load,
        LinkOptions {
            lints,
            ..Default::default()
        },
    );
    told(&found, "rp 2", GHOST)
}

#[test]
fn a_client_entity_of_an_entity_a_pack_defines_resolves_in_lower_case() {
    assert_eq!(identified("demo:ghost", LoadOptions::default(), true), []);
    assert_eq!(identified("Demo:Ghost", LoadOptions::default(), true), []);
}

#[test]
fn a_client_entity_of_an_entity_of_the_game_resolves_with_a_host_and_without_one() {
    // Without a host the crate's own list of the game's entities answers.
    assert_eq!(
        identified("minecraft:pig", LoadOptions::default(), true),
        []
    );
    let host = hosted(&[("entity", "demo:hosted")]);
    assert_eq!(identified("demo:hosted", host, true), []);
}

#[test]
fn a_client_entity_of_no_entity_is_a_lint_note() {
    assert_eq!(
        identified("Demo:Nobody", LoadOptions::default(), true),
        [says(
            NOTE,
            INFO,
            &client_entity_at("identifier"),
            "entity",
            "demo:nobody"
        )]
    );
    assert_eq!(identified("Demo:Nobody", LoadOptions::default(), false), []);
    // A host is believed when it says no.
    let host = hosted(&[("entity", "demo:hosted")]);
    assert_eq!(
        identified("minecraft:pig", host, true),
        [says(
            NOTE,
            INFO,
            &client_entity_at("identifier"),
            "entity",
            "minecraft:pig"
        )]
    );
}

/// An atomic client entity has no behaviour-pack entity: its identifier is not looked up.
#[cfg(feature = "entity_client_atomic")]
#[test]
fn the_identifier_of_an_atomic_client_entity_names_no_entity() {
    assert_eq!(wisp("", &[]), []);
}
