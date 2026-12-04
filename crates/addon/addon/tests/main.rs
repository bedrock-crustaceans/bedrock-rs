//! The one test binary of this crate. Every file of `tests/` is a module here: a test binary
//! each cost a link and a copy of every dependency on disk.
//!
//! A new test file needs its `mod` line below; `every_test_file_is_a_module` fails without it.

#![allow(
    clippy::duplicate_mod,
    reason = "the files a few suites share stay `#[path]` modules of each suite"
)]

#[path = "aim_assist.rs"]
mod aim_assist;
#[path = "animation.rs"]
mod animation;
#[path = "animation_controller.rs"]
mod animation_controller;
#[path = "attachable.rs"]
mod attachable;
#[path = "behavior_tree.rs"]
mod behavior_tree;
#[path = "below_floor.rs"]
mod below_floor;
#[path = "biome_client.rs"]
mod biome_client;
#[path = "biome_client_legacy.rs"]
mod biome_client_legacy;
#[path = "biome_server.rs"]
mod biome_server;
#[path = "block_client.rs"]
mod block_client;
#[path = "block_culling.rs"]
mod block_culling;
#[path = "block_server.rs"]
mod block_server;
#[path = "byte_order_mark.rs"]
mod byte_order_mark;
#[path = "camera.rs"]
mod camera;
#[path = "characterize_unknown.rs"]
mod characterize_unknown;
#[path = "codes_tables.rs"]
mod codes_tables;
#[path = "crafting_catalog.rs"]
mod crafting_catalog;
#[path = "credits.rs"]
mod credits;
#[path = "ddui.rs"]
mod ddui;
#[path = "deep_types.rs"]
mod deep_types;
#[path = "deferred_settings.rs"]
mod deferred_settings;
#[path = "determinism.rs"]
mod determinism;
#[path = "determinism_link.rs"]
mod determinism_link;
#[path = "diagnostic_ids.rs"]
mod diagnostic_ids;
#[path = "dialogue.rs"]
mod dialogue;
#[path = "dimension.rs"]
mod dimension;
#[path = "duplicates.rs"]
mod duplicates;
#[path = "entity_client.rs"]
mod entity_client;
#[path = "entity_client_atomic.rs"]
mod entity_client_atomic;
#[path = "entity_server.rs"]
mod entity_server;
#[path = "escapes.rs"]
mod escapes;
#[path = "feature.rs"]
mod feature;
#[path = "feature_rules.rs"]
mod feature_rules;
#[path = "flipbooks.rs"]
mod flipbooks;
#[path = "fog.rs"]
mod fog;
#[path = "font.rs"]
mod font;
#[path = "function.rs"]
mod function;
#[path = "geometry.rs"]
mod geometry;
#[path = "item.rs"]
mod item;
#[path = "jigsaw.rs"]
mod jigsaw;
#[path = "json_schema.rs"]
mod json_schema;
#[path = "json_ui.rs"]
mod json_ui;
#[path = "lang_languages.rs"]
mod lang_languages;
#[path = "link.rs"]
mod link;
#[path = "link_shape.rs"]
mod link_shape;
#[path = "loader.rs"]
mod loader;
#[path = "loading_messages.rs"]
mod loading_messages;
#[path = "loot.rs"]
mod loot;
#[path = "material.rs"]
mod material;
#[path = "module_independence.rs"]
mod module_independence;
#[path = "music.rs"]
mod music;
#[path = "non_finite.rs"]
mod non_finite;
#[path = "non_finite_duplicates.rs"]
mod non_finite_duplicates;
#[path = "non_finite_stack.rs"]
mod non_finite_stack;
#[path = "one_finding_per_number.rs"]
mod one_finding_per_number;
#[path = "pack_repository.rs"]
mod pack_repository;
#[path = "pack_settings.rs"]
mod pack_settings;
#[path = "pack_stack.rs"]
mod pack_stack;
#[path = "pack_vanilla.rs"]
mod pack_vanilla;
#[path = "pack_world.rs"]
mod pack_world;
#[path = "package_includes.rs"]
mod package_includes;
#[path = "particle.rs"]
mod particle;
#[path = "persona.rs"]
mod persona;
#[path = "poi.rs"]
mod poi;
#[path = "recipe.rs"]
mod recipe;
#[path = "rejected_winner_a.rs"]
mod rejected_winner_a;
#[path = "rejected_winner_b.rs"]
mod rejected_winner_b;
#[path = "rejected_winner_c.rs"]
mod rejected_winner_c;
#[path = "render_controller.rs"]
mod render_controller;
#[path = "script_bundle.rs"]
mod script_bundle;
#[path = "script_module.rs"]
mod script_module;
#[path = "skin.rs"]
mod skin;
#[path = "skip_fields.rs"]
mod skip_fields;
#[path = "sound_bindings.rs"]
mod sound_bindings;
#[path = "sound_definitions_client.rs"]
mod sound_definitions_client;
#[path = "sound_definitions_server.rs"]
mod sound_definitions_server;
#[path = "sound_file.rs"]
mod sound_file;
#[path = "spawn_groups.rs"]
mod spawn_groups;
#[path = "spawn_rules.rs"]
mod spawn_rules;
#[path = "splashes.rs"]
mod splashes;
#[path = "strict_maps.rs"]
mod strict_maps;
#[path = "structure.rs"]
mod structure;
#[path = "texture_atlas.rs"]
mod texture_atlas;
#[path = "texture_list.rs"]
mod texture_list;
#[path = "texture_set.rs"]
mod texture_set;
#[path = "texture_ui_info.rs"]
mod texture_ui_info;
#[path = "trade.rs"]
mod trade;
#[path = "trim.rs"]
mod trim;
#[path = "unknown_table.rs"]
mod unknown_table;
#[path = "voxel_shape.rs"]
mod voxel_shape;
#[path = "wide_integers.rs"]
mod wide_integers;
#[path = "writable.rs"]
mod writable;
#[path = "writable_2.rs"]
mod writable_2;
#[path = "writable_3.rs"]
mod writable_3;
#[path = "writable_4.rs"]
mod writable_4;
#[path = "writable_legacy.rs"]
mod writable_legacy;
#[path = "writable_legacy_block.rs"]
mod writable_legacy_block;
#[path = "writable_legacy_entity.rs"]
mod writable_legacy_entity;
#[path = "writable_legacy_entity_2.rs"]
mod writable_legacy_entity_2;
#[path = "writable_legacy_entity_3.rs"]
mod writable_legacy_entity_3;
#[path = "writable_legacy_entity_4.rs"]
mod writable_legacy_entity_4;
#[path = "writable_legacy_entity_5.rs"]
mod writable_legacy_entity_5;
#[path = "writable_legacy_entity_6.rs"]
mod writable_legacy_entity_6;
#[path = "writable_legacy_entity_7.rs"]
mod writable_legacy_entity_7;
#[path = "writable_legacy_entity_8.rs"]
mod writable_legacy_entity_8;
#[path = "writable_legacy_item.rs"]
mod writable_legacy_item;
#[path = "writer.rs"]
mod writer;
#[path = "writer_round_trip.rs"]
mod writer_round_trip;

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
