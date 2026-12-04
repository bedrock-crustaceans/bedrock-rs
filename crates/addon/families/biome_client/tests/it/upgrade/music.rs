//! The music table of the step from 1.21.70, gated by the world's base-game version, and the
//! underwater music of the step from 1.21.100. The world's version is the load context's; the game
//! reads the joined world's.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{BaseGameVersion, ENGINE_VERSION};
use bedrock_addon_family_biome_client::component::BiomeMusic;

use crate::common::{biome, component, context, has_at, json, loads, music, synthesized, world};

/// The context in a world of the engine version.
fn engine_world() -> bedrock_addon_core::load::LoadContext {
    world(
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch,
    )
}

/// The deep dark came with 1.19.0: a world below it gets no music for it.
#[test]
fn the_deep_dark_s_music_needs_a_world_of_1_19_0() {
    assert_eq!(music("minecraft:deep_dark", &world(1, 0, 0)), None);
    assert_eq!(music("minecraft:deep_dark", &world(1, 18, 30)), None);
    let deep_dark = Some("deep_dark".to_owned());
    assert_eq!(music("minecraft:deep_dark", &world(1, 19, 0)), deep_dark);
    assert_eq!(music("minecraft:deep_dark", &engine_world()), deep_dark);
}

/// A world of any version, and a load with no world version, get every entry. The game always
/// has a world; a pack read on its own has none, and we apply the whole table.
#[test]
fn a_world_of_any_version_gets_every_music_entry() {
    let deep_dark = Some("deep_dark".to_owned());
    let mut any = context();
    any.world_base_game_version = BaseGameVersion::ANY;
    assert_eq!(music("minecraft:deep_dark", &any), deep_dark);
    assert_eq!(music("minecraft:deep_dark", &context()), deep_dark);
}

#[test]
fn an_incompatible_world_gets_no_music_entry() {
    let mut never = context();
    never.world_base_game_version = BaseGameVersion::INCOMPATIBLE;
    assert_eq!(music("minecraft:deep_dark", &never), None);
}

/// 1.21.80 is not below `MUSIC_UPGRADE_BEFORE`.
#[test]
fn the_deep_dark_s_music_is_inserted_below_1_21_80() {
    let later = loads(&biome("1.21.80", "minecraft:deep_dark", ""), &context());
    assert_eq!(component(&later, "minecraft:biome_music"), None);
    let last = loads(&biome("1.21.79", "minecraft:deep_dark", ""), &context());
    assert!(component(&last, "minecraft:biome_music").is_some());
}

/// Each group of the table at its own world version.
#[test]
fn each_music_group_starts_at_its_own_world_version() {
    for (identifier, before, since, definition) in [
        ("minecraft:the_end", (1, 13, 0), (1, 14, 0), "end"),
        ("minecraft:hell", (1, 15, 0), (1, 16, 0), "hell"),
        ("minecraft:meadow", (1, 17, 40), (1, 18, 0), "meadow"),
        ("minecraft:forest", (1, 18, 30), (1, 19, 0), "forest"),
        (
            "minecraft:basalt_deltas",
            (1, 19, 20),
            (1, 19, 30),
            "basalt_deltas",
        ),
        (
            "minecraft:cherry_grove",
            (1, 19, 80),
            (1, 20, 0),
            "cherry_grove",
        ),
    ] {
        let (a, b, c) = before;
        assert_eq!(music(identifier, &world(a, b, c)), None, "{identifier}");
        let (a, b, c) = since;
        assert_eq!(
            music(identifier, &world(a, b, c)),
            Some(definition.to_owned()),
            "{identifier}"
        );
    }
}

/// The 43 keys of vanilla's music table.
const MUSIC_KEYS: [&str; 43] = [
    "the_end",
    "endboss",
    "nether",
    "crimson_forest",
    "hell",
    "soulsand_valley",
    "dripstone_caves",
    "frozen_peaks",
    "grove",
    "jagged_peaks",
    "lush_caves",
    "meadow",
    "snowy_slopes",
    "stony_peaks",
    "bamboo_jungle",
    "bamboo_jungle_hills",
    "birch_forest",
    "birch_forest_hills",
    "birch_forest_mutated",
    "deep_dark",
    "flower_forest",
    "forest",
    "jungle",
    "jungle_hills",
    "jungle_mutated",
    "mangrove_swamp",
    "mega_taiga",
    "mesa_plateau",
    "mesa_plateau_mutated",
    "redwood_taiga_hills_mutated",
    "redwood_taiga_mutated",
    "roofed_forest",
    "roofed_forest_mutated",
    "swampland",
    "swampland_mutated",
    "basalt_deltas",
    "cherry_grove",
    "desert",
    "desert_hills",
    "desert_mutated",
    "jungle_edge",
    "mesa",
    "warped_forest",
];

/// Every key of the table has its definition: its own name but for the End's and the warped
/// forest's; a biome outside the table gets none.
#[test]
fn the_music_table_has_vanilla_s_43_keys() {
    let cx = context();
    for key in MUSIC_KEYS {
        let expected = match key {
            "the_end" => "end",
            "warped_forest" => "",
            other => other,
        };
        assert_eq!(
            music(&format!("minecraft:{key}"), &cx).as_deref(),
            Some(expected),
            "{key}"
        );
    }
    assert_eq!(music("minecraft:plains", &cx), None);
    assert_eq!(music("minecraft:sulfur_caves", &cx), None);
}

#[test]
fn the_music_table_is_keyed_by_the_minecraft_name() {
    let cx = context();
    for key in MUSIC_KEYS {
        assert_eq!(music(&format!("myns:{key}"), &cx), None, "{key}");
    }
}

#[test]
fn the_endboss_and_nether_entries_apply_in_a_world_of_the_engine_version() {
    let engine = engine_world();
    assert_eq!(
        music("minecraft:endboss", &engine),
        Some("endboss".to_owned())
    );
    assert_eq!(
        music("minecraft:nether", &engine),
        Some("nether".to_owned())
    );
}

/// The warped forest's definition is empty, and inserted all the same.
#[test]
fn the_warped_forest_gets_an_empty_music_definition() {
    let loaded = loads(
        &biome("1.21.70", "minecraft:warped_forest", ""),
        &world(1, 21, 0),
    );
    assert_eq!(
        component(&loaded, "minecraft:biome_music"),
        Some(json(r#"{"music_definition": ""}"#))
    );
}

#[test]
fn the_warped_forest_s_music_needs_a_world_of_1_21_0() {
    let before = loads(
        &biome("1.21.70", "minecraft:warped_forest", ""),
        &world(1, 20, 80),
    );
    assert_eq!(component(&before, "minecraft:biome_music"), None);
}

#[test]
fn a_music_definition_the_author_wrote_is_kept() {
    let loaded = loads(
        &biome(
            "1.21.70",
            "minecraft:forest",
            r#""minecraft:biome_music": {"music_definition": "mine"}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:biome_music"),
        Some(json(r#"{"music_definition": "mine"}"#))
    );
    assert!(!synthesized(&loaded).contains(&"minecraft:biome_music"));
}

/// An author's music component without a definition gets the table's, told as an
/// information; the component stays the author's.
#[test]
fn a_music_component_without_a_definition_gets_the_table_s() {
    let filled = loads(
        &biome(
            "1.21.70",
            "minecraft:forest",
            r#""minecraft:biome_music": {"volume_multiplier": 0.5}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&filled, "minecraft:biome_music"),
        Some(json(
            r#"{"volume_multiplier": 0.5, "music_definition": "forest"}"#
        ))
    );
    assert!(has_at(
        filled.diagnostics(),
        |c| matches!(c.id(), "core/synthesized_component"),
        Severity::Info,
        "/minecraft:client_biome/components/minecraft:biome_music",
    ));
    assert!(!synthesized(&filled).contains(&"minecraft:biome_music"));
}

#[test]
fn a_biome_without_a_music_row_keeps_its_music_as_written() {
    let untouched = loads(
        &biome(
            "1.21.70",
            "minecraft:plains",
            r#""minecraft:biome_music": {"volume_multiplier": 0.5}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&untouched, "minecraft:biome_music"),
        Some(json(r#"{"volume_multiplier": 0.5}"#))
    );
}

#[test]
fn an_ocean_s_music_plays_under_water() {
    let loaded = loads(
        &biome(
            "1.21.100",
            "minecraft:ocean",
            r#""minecraft:biome_music": {"volume_multiplier": 0.5}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:biome_music"),
        Some(json(
            r#"{"volume_multiplier": 0.5, "underwater_music": true}"#
        ))
    );
}

#[test]
fn the_thirteen_water_biomes_get_underwater_music() {
    for identifier in [
        "legacy_frozen_ocean",
        "ocean",
        "deep_ocean",
        "warm_ocean",
        "deep_warm_ocean",
        "lukewarm_ocean",
        "deep_lukewarm_ocean",
        "cold_ocean",
        "deep_cold_ocean",
        "frozen_ocean",
        "deep_frozen_ocean",
        "river",
        "frozen_river",
    ] {
        let inserted = loads(
            &biome("1.21.100", &format!("minecraft:{identifier}"), ""),
            &context(),
        );
        assert_eq!(
            component(&inserted, "minecraft:biome_music"),
            Some(json(r#"{"underwater_music": true}"#)),
            "{identifier}"
        );
        assert!(
            inserted
                .components
                .get::<BiomeMusic>()
                .unwrap()
                .underwater_music()
        );
    }
}

#[test]
fn a_land_biome_s_music_does_not_play_under_water() {
    let land = loads(
        &biome(
            "1.21.100",
            "minecraft:plains",
            r#""minecraft:biome_music": {"volume_multiplier": 0.5}"#,
        ),
        &context(),
    );
    assert!(
        !land
            .components
            .get::<BiomeMusic>()
            .unwrap()
            .underwater_music()
    );
}

/// The 1.21.110 music type has `underwater_music = false` in the game for a biome that is no
/// water biome; we leave the member absent, and the accessor reads that `false`.
#[test]
fn an_upgraded_biome_music_has_no_underwater_music_member() {
    let loaded = loads(&crate::common::upgraded_music(), &context());
    assert_eq!(
        component(&loaded, "minecraft:biome_music"),
        Some(json(
            r#"{"volume_multiplier": 0.5, "music_definition": "m"}"#
        ))
    );
    assert!(
        !loaded
            .components
            .get::<BiomeMusic>()
            .unwrap()
            .underwater_music()
    );
}
