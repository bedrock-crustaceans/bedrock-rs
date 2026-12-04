//! The smoke tests over the game's own files: one module per family (or group of families), each
//! loading the files the game ships through the `Driver` and requiring them to load without an
//! error-level finding, with the counts and findings pinned where the module says so.
//!
//! The game's files are not in the repository: the tests read them from the folder
//! `BEDROCK_ADDON_CORPUS` names and print `SKIPPED (not a pass): ...` without it, which is no
//! pass. Run one family with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p
//! bedrock_addon_std smoke::<family>::`.

mod animation;
mod attachable;
mod behavior_tree;
mod biome_client_legacy;
mod biome_server;
mod block_client;
mod block_culling;
mod block_server;
mod camera;
mod crafting_catalog;
mod credits;
mod ddui;
mod deferred_settings;
mod dialogue;
mod entity_client;
mod entity_client_atomic;
mod entity_server;
mod feature;
mod flipbooks;
mod fog;
mod font;
mod function;
mod geometry;
mod item;
mod jigsaw;
mod json_ui;
mod legacy_path_mapping;
mod loading_messages;
mod loot;
mod material;
mod pack_settings;
mod packs;
mod particle;
mod persona;
mod poi;
mod recipe;
mod render_controller;
mod script;
#[cfg(feature = "script")]
mod script_config;
mod skin;
mod sound_definitions_server;
mod sounds;
mod spawn;
mod splashes;
mod structure;
mod text;
mod texture_atlas;
mod texture_list;
mod texture_set;
mod texture_ui_info;
mod trade;
mod voxel_shape;
mod worldgen;
