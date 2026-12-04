//! The one test binary of this crate. Every file of `tests/` is a module here: a test binary
//! each cost a link and a copy of every dependency on disk.
//!
//! A new test file needs its `mod` line below; `every_test_file_is_a_module` fails without it.

#![allow(
    clippy::duplicate_mod,
    reason = "the files a few suites share stay `#[path]` modules of each suite"
)]

#[path = "aabb_volumes.rs"]
pub mod aabb_volumes;
#[path = "actor.rs"]
pub mod actor;
#[path = "actor_add_path.rs"]
pub mod actor_add_path;
#[path = "actor_counter.rs"]
pub mod actor_counter;
#[path = "actor_digest_version.rs"]
pub mod actor_digest_version;
#[path = "actor_storage_key.rs"]
pub mod actor_storage_key;
#[path = "actor_write.rs"]
pub mod actor_write;
#[path = "biome3d.rs"]
pub mod biome3d;
#[path = "biomes3d_write.rs"]
pub mod biomes3d_write;
#[path = "bit_layers.rs"]
pub mod bit_layers;
#[path = "block_entity.rs"]
pub mod block_entity;
#[path = "border_blocks.rs"]
pub mod border_blocks;
#[path = "checksums.rs"]
pub mod checksums;
#[path = "chunk_records.rs"]
pub mod chunk_records;
#[path = "chunk_version.rs"]
pub mod chunk_version;
#[path = "data2d.rs"]
pub mod data2d;
#[path = "finalized_state.rs"]
pub mod finalized_state;
#[path = "fixtures_test.rs"]
pub mod fixtures_test;
#[path = "flat_records.rs"]
pub mod flat_records;
#[path = "hardcoded_spawn_areas.rs"]
pub mod hardcoded_spawn_areas;
#[path = "height_range.rs"]
pub mod height_range;
#[path = "key_dimension_widening.rs"]
pub mod key_dimension_widening;
#[path = "keys.rs"]
pub mod keys;
#[path = "legacy_terrain.rs"]
pub mod legacy_terrain;
#[path = "level_test.rs"]
pub mod level_test;
#[path = "metadata_dictionary.rs"]
pub mod metadata_dictionary;
#[path = "metadata_dictionary_write.rs"]
pub mod metadata_dictionary_write;
#[path = "nbt_actor_storage_key.rs"]
pub mod nbt_actor_storage_key;
#[path = "nbt_string_encoding.rs"]
pub mod nbt_string_encoding;
#[path = "palette_reserve.rs"]
pub mod palette_reserve;
#[path = "parts.rs"]
pub mod parts;
#[path = "phase4_string_keys.rs"]
pub mod phase4_string_keys;
#[path = "player.rs"]
pub mod player;
#[path = "proptest_actor_ticks.rs"]
pub mod proptest_actor_ticks;
#[path = "proptest_chunk_records.rs"]
pub mod proptest_chunk_records;
#[path = "proptest_flat_records.rs"]
pub mod proptest_flat_records;
#[path = "proptest_key.rs"]
pub mod proptest_key;
#[path = "proptest_settings.rs"]
pub mod proptest_settings;
#[path = "proptest_subchunk.rs"]
pub mod proptest_subchunk;
#[path = "proptest_terrain_biome_heightmap.rs"]
pub mod proptest_terrain_biome_heightmap;
#[path = "raw_keys.rs"]
pub mod raw_keys;
#[path = "retarget_biomes.rs"]
pub mod retarget_biomes;
#[path = "settings_write.rs"]
pub mod settings_write;
#[path = "simd.rs"]
pub mod simd;
#[path = "subchunk_key_offset.rs"]
pub mod subchunk_key_offset;
#[path = "test.rs"]
pub mod test;
#[path = "ticks.rs"]
pub mod ticks;
#[path = "upgrade.rs"]
pub mod upgrade;
#[path = "upgrade_path.rs"]
pub mod upgrade_path;
#[path = "version_matrix.rs"]
pub mod version_matrix;
#[path = "write_sync.rs"]
pub mod write_sync;
#[path = "write_target.rs"]
pub mod write_target;

#[test]
fn every_test_file_is_a_module() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let main = include_str!("main.rs");
    for entry in std::fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if let Some(stem) = name.strip_suffix(".rs")
            && stem != "main"
        {
            assert!(
                main.lines().any(|line| line == format!("pub mod {stem};")),
                "tests/{name} is not a module of tests/main.rs"
            );
        }
    }
}
