//! An attachable and a client entity of one identifier
//! (`src/pack/link/visual/attachable_entity_client.rs`). The game keeps both kinds in one map;
//! this crate keeps them apart and tells the collision at the attachable.

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::game_link_with as link_with;
use super::common::*;

fn collisions(entity_id: &str, attachable_id: &str) -> Vec<Told> {
    let entity = entity_client(entity_id, "");
    let text = attachable(attachable_id, "");
    let found = link_with(
        &[],
        &[("entity/thing.entity.json", &entity), (WAND, &text)],
        LoadOptions::default(),
        // Ours: the shared map merges in silence: a lint.
        LinkOptions::default(),
    );
    told(&found, "rp 2", WAND)
        .into_iter()
        .filter(|said| said.0 == "core/identifier_collision")
        .collect()
}

#[test]
fn an_attachable_and_a_client_entity_of_one_identifier_collide_in_any_case() {
    let expected = |id: &str| {
        [says(
            "core/identifier_collision",
            INFO,
            &attachable_at("identifier"),
            "entity",
            id,
        )]
    };
    assert_eq!(
        collisions("minecraft:pig", "minecraft:pig"),
        expected("minecraft:pig")
    );
    assert_eq!(
        collisions("Minecraft:Pig", "minecraft:PIG"),
        expected("minecraft:PIG")
    );
}

#[test]
fn an_attachable_and_a_client_entity_of_other_identifiers_do_not_collide() {
    assert_eq!(collisions("minecraft:pig", "minecraft:pig_saddle"), []);
}
