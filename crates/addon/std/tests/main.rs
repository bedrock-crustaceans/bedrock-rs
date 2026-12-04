//! The one test binary of this crate. Every file of `tests/` is a module here: a test binary
//! each cost a link and a copy of every dependency on disk.
//!
//! A new test file needs its `mod` line below; `every_test_file_is_a_module` fails without it.

#![allow(
    clippy::duplicate_mod,
    reason = "the files a few suites share stay `#[path]` modules of each suite"
)]

#[path = "deep_documents.rs"]
mod deep_documents;
#[path = "driver.rs"]
mod driver;
#[path = "driver_packs.rs"]
mod driver_packs;
#[path = "full.rs"]
mod full;
#[path = "full_checks.rs"]
mod full_checks;
#[path = "full_client_install_a.rs"]
mod full_client_install_a;
#[path = "full_client_install_a_link.rs"]
mod full_client_install_a_link;
#[path = "full_client_install_a_write.rs"]
mod full_client_install_a_write;
#[path = "full_client_install_b.rs"]
mod full_client_install_b;
#[path = "full_client_install_b_link.rs"]
mod full_client_install_b_link;
#[path = "full_client_install_b_write.rs"]
mod full_client_install_b_write;
#[path = "full_samples.rs"]
mod full_samples;
#[path = "full_samples_link.rs"]
mod full_samples_link;
#[path = "full_samples_write.rs"]
mod full_samples_write;
#[path = "full_server_install_link.rs"]
mod full_server_install_link;
#[path = "full_server_install_write.rs"]
mod full_server_install_write;
#[path = "full_split_client.rs"]
mod full_split_client;
#[path = "full_split_client_link.rs"]
mod full_split_client_link;
#[path = "full_split_client_write.rs"]
mod full_split_client_write;
#[path = "full_split_server.rs"]
mod full_split_server;
#[path = "full_split_server_link.rs"]
mod full_split_server_link;
#[path = "full_split_server_write.rs"]
mod full_split_server_write;
#[path = "full_strategies.rs"]
mod full_strategies;
#[path = "full_strategies_client_install_a.rs"]
mod full_strategies_client_install_a;
#[path = "full_strategies_client_install_b.rs"]
mod full_strategies_client_install_b;
#[path = "io.rs"]
mod io;
#[path = "keys.rs"]
mod keys;
#[path = "pack_settings.rs"]
mod pack_settings;
#[path = "package_includes.rs"]
mod package_includes;
#[path = "read.rs"]
mod read;
#[path = "script_config.rs"]
mod script_config;
#[path = "small_stack.rs"]
mod small_stack;
#[path = "small_stack_feature.rs"]
mod small_stack_feature;
#[path = "smoke_animation.rs"]
mod smoke_animation;
#[path = "smoke_attachable.rs"]
mod smoke_attachable;
#[path = "smoke_behavior_tree.rs"]
mod smoke_behavior_tree;
#[path = "smoke_biome_client_legacy.rs"]
mod smoke_biome_client_legacy;
#[path = "smoke_biome_server.rs"]
mod smoke_biome_server;
#[path = "smoke_block_client.rs"]
mod smoke_block_client;
#[path = "smoke_block_culling.rs"]
mod smoke_block_culling;
#[path = "smoke_block_server.rs"]
mod smoke_block_server;
#[path = "smoke_camera.rs"]
mod smoke_camera;
#[path = "smoke_catalog.rs"]
mod smoke_catalog;
#[path = "smoke_ddui.rs"]
mod smoke_ddui;
#[path = "smoke_dialogue.rs"]
mod smoke_dialogue;
#[path = "smoke_entity_client.rs"]
mod smoke_entity_client;
#[path = "smoke_entity_client_atomic.rs"]
mod smoke_entity_client_atomic;
#[path = "smoke_entity_server.rs"]
mod smoke_entity_server;
#[path = "smoke_feature.rs"]
mod smoke_feature;
#[path = "smoke_flipbook_textures.rs"]
mod smoke_flipbook_textures;
#[path = "smoke_fog.rs"]
mod smoke_fog;
#[path = "smoke_function.rs"]
mod smoke_function;
#[path = "smoke_geometry.rs"]
mod smoke_geometry;
#[path = "smoke_item.rs"]
mod smoke_item;
#[path = "smoke_item_texture.rs"]
mod smoke_item_texture;
#[path = "smoke_jigsaw.rs"]
mod smoke_jigsaw;
#[path = "smoke_loot.rs"]
mod smoke_loot;
#[path = "smoke_materials.rs"]
mod smoke_materials;
#[path = "smoke_packs.rs"]
mod smoke_packs;
#[path = "smoke_particle.rs"]
mod smoke_particle;
#[path = "smoke_persona_piece.rs"]
mod smoke_persona_piece;
#[path = "smoke_poi.rs"]
mod smoke_poi;
#[path = "smoke_recipe.rs"]
mod smoke_recipe;
#[path = "smoke_render_configs.rs"]
mod smoke_render_configs;
#[path = "smoke_render_controller.rs"]
mod smoke_render_controller;
#[path = "smoke_rp_misc.rs"]
mod smoke_rp_misc;
#[path = "smoke_script_bundle.rs"]
mod smoke_script_bundle;
#[path = "smoke_script_module.rs"]
mod smoke_script_module;
#[path = "smoke_sound_definitions_server.rs"]
mod smoke_sound_definitions_server;
#[path = "smoke_sounds.rs"]
mod smoke_sounds;
#[path = "smoke_spawn.rs"]
mod smoke_spawn;
#[path = "smoke_structure.rs"]
mod smoke_structure;
#[path = "smoke_terrain_texture.rs"]
mod smoke_terrain_texture;
#[path = "smoke_text.rs"]
mod smoke_text;
#[path = "smoke_texture_set.rs"]
mod smoke_texture_set;
#[path = "smoke_textures_list.rs"]
mod smoke_textures_list;
#[path = "smoke_trading.rs"]
mod smoke_trading;
#[path = "smoke_ui.rs"]
mod smoke_ui;
#[path = "smoke_voxel_shape.rs"]
mod smoke_voxel_shape;
#[path = "smoke_worldgen.rs"]
mod smoke_worldgen;
#[path = "vanilla_gate.rs"]
mod vanilla_gate;
#[path = "world_order.rs"]
mod world_order;
#[path = "write.rs"]
mod write;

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
                main.lines().any(|line| line == format!("mod {stem};")),
                "tests/{name} is not a module of tests/main.rs"
            );
        }
    }
}
