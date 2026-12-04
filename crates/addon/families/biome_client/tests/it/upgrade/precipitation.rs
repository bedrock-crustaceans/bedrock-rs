//! The precipitation the step from 1.21.100 inserts for the nether biomes.

use crate::common::{biome, component, context, json, loads};

/// Each nether biome with particles gets exactly its one member.
#[test]
fn the_nether_biomes_get_their_precipitation() {
    for (identifier, expected) in [
        ("minecraft:basalt_deltas", r#"{"white_ash": 2.0}"#),
        ("minecraft:crimson_forest", r#"{"red_spores": 0.25}"#),
        ("minecraft:soulsand_valley", r#"{"ash": 0.05}"#),
        ("minecraft:warped_forest", r#"{"blue_spores": 0.25}"#),
    ] {
        let loaded = loads(&biome("1.21.100", identifier, ""), &context());
        assert_eq!(
            component(&loaded, "minecraft:precipitation"),
            Some(json(expected)),
            "{identifier}"
        );
    }
}

#[test]
fn the_nether_wastes_get_no_precipitation() {
    let other = loads(&biome("1.21.100", "minecraft:hell", ""), &context());
    assert_eq!(component(&other, "minecraft:precipitation"), None);
}
