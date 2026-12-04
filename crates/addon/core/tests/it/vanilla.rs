//! The generated vanilla tables as a user of `bedrock_addon_core::vanilla` sees them: `ActorType`
//! (the game's identifier-to-type lookup, the runtime-identifier fallback and the `Mob` default)
//! and its numeric ids, and the tables core re-exports from `bedrock_addon_vanilla`. The join
//! table and its generator are checked by xtask's own tests (`xtask/src/actor_types.rs`); the
//! lists and the command table by `bedrock_addon_vanilla`'s.

use bedrock_addon_core::vanilla::{self, ActorType};

#[test]
fn a_vanilla_identifier_names_its_type() {
    assert_eq!(
        ActorType::from_identifier("minecraft:enderman"),
        Some(ActorType::Enderman)
    );
    assert_eq!(ActorType::Enderman.id(), 0xb26);
    assert_eq!(ActorType::Enderman.identifier(), Some("minecraft:enderman"));
}

#[test]
fn a_bare_vanilla_name_is_the_minecraft_identifier() {
    assert_eq!(ActorType::from_identifier("pig"), Some(ActorType::Pig));
}

#[test]
fn a_custom_identifier_names_no_type() {
    assert_eq!(ActorType::from_identifier("demo:ghost"), None);
    assert_eq!(ActorType::from_identifier("demo:pig"), None);
    assert_eq!(ActorType::from_identifier(""), None);
    assert_eq!(ActorType::from_identifier("minecraft:"), None);
}

#[test]
fn identifiers_are_case_sensitive() {
    assert_eq!(ActorType::from_identifier("minecraft:Pig"), None);
}

#[test]
fn a_vanilla_identifier_keeps_its_type_whatever_the_runtime_identifier() {
    assert_eq!(
        ActorType::for_entity("minecraft:zombie", Some("minecraft:skeleton")),
        ActorType::Zombie
    );
}

#[test]
fn a_custom_identifier_takes_its_runtime_identifiers_type() {
    assert_eq!(
        ActorType::for_entity("demo:arrowish", Some("minecraft:arrow")),
        ActorType::Arrow
    );
    assert_eq!(ActorType::Arrow.id(), 0x00c0_0050);
}

#[test]
fn a_custom_identifier_without_a_runtime_identifier_is_mob() {
    let mob = ActorType::for_entity("demo:ghost", None);
    assert_eq!(mob, ActorType::Mob);
    assert_eq!(mob.id(), 0x100);
    assert_eq!(mob.identifier(), None);
}

#[test]
fn a_custom_identifier_whose_runtime_identifier_is_not_vanilla_is_mob() {
    assert_eq!(
        ActorType::for_entity("demo:ghost", Some("demo:spirit")),
        ActorType::Mob
    );
    assert_eq!(
        ActorType::for_entity("demo:ghost", Some("")),
        ActorType::Mob
    );
}

#[test]
fn well_known_types_have_the_games_ids() {
    // Four ids the game's entity table is known for, and a few more of the same table.
    for (identifier, id) in [
        ("minecraft:enderman", 0xb26),
        ("minecraft:wither", 0x0001_0b34),
        ("minecraft:ender_dragon", 0xb35),
        ("minecraft:boat", 0x5a),
        ("minecraft:pig", 0x130c),
        ("minecraft:player", 0x13f),
        ("minecraft:zombie", 0x0003_0b20),
        ("minecraft:villager_v2", 0x0100_0373),
        ("minecraft:xp_orb", 0x45),
    ] {
        let actor_type = ActorType::from_identifier(identifier)
            .unwrap_or_else(|| panic!("{identifier} is vanilla"));
        assert_eq!(actor_type.id(), id, "{identifier}");
    }
}

#[test]
fn the_mob_bit_tells_mobs_from_other_actors() {
    // `actor_type & 0x100` is the game's mob test: every mob type carries that bit.
    assert_ne!(ActorType::Mob.id() & 0x100, 0);
    assert_ne!(ActorType::Pig.id() & 0x100, 0);
    assert_eq!(ActorType::Arrow.id() & 0x100, 0);
    assert_eq!(ActorType::Minecart.id() & 0x100, 0);
}

#[test]
fn every_vanilla_entity_list_entry_has_an_actor_type() {
    for identifier in vanilla::ids().entities {
        assert!(
            ActorType::from_identifier(identifier).is_some(),
            "{identifier}"
        );
    }
}

#[test]
fn the_core_tables_are_the_data_crate_s() {
    assert!(std::ptr::eq(vanilla::ids(), bedrock_addon_vanilla::ids()));
    assert!(std::ptr::eq(
        vanilla::commands(),
        bedrock_addon_vanilla::commands()
    ));
    assert!(std::ptr::eq(
        vanilla::command_enums(),
        bedrock_addon_vanilla::command_enums()
    ));
}
