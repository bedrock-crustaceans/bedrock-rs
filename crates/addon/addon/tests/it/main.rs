//! The integration tests of `bedrock_addon`, one test target: what needs the composing crate
//! (a stack, the link pass, a rule over two families, the pack writer, the loaders). A module
//! per family or concern; one that needs a family is built only with that family's feature.
//! The helpers several modules share are in `common`, its macros declared first.

#[macro_use]
mod common;

#[cfg(feature = "aim_assist")]
mod aim_assist;
#[cfg(feature = "animation")]
mod animation;
#[cfg(feature = "animation_controller")]
mod animation_controller;
#[cfg(feature = "attachable")]
mod attachable;
#[cfg(feature = "behavior_tree")]
mod behavior_tree;
#[cfg(any(
    feature = "camera",
    feature = "poi",
    feature = "feature_rules",
    feature = "voxel_shape",
    feature = "jigsaw",
    feature = "spawn_rules",
    feature = "deferred_settings",
    feature = "block_culling",
    feature = "crafting_catalog",
    feature = "aim_assist",
    feature = "biome_server",
    feature = "dimension",
    feature = "spawn_groups",
    feature = "sound_definitions_server",
))]
mod below_floor;
#[cfg(feature = "biome_client")]
mod biome_client;
#[cfg(feature = "biome_client_legacy")]
mod biome_client_legacy;
#[cfg(feature = "biome_server")]
mod biome_server;
#[cfg(feature = "block_client")]
mod block_client;
#[cfg(feature = "block_culling")]
mod block_culling;
#[cfg(feature = "block_server")]
mod block_server;
#[cfg(feature = "full")]
mod byte_order_mark;
#[cfg(feature = "camera")]
mod camera;
#[cfg(feature = "crafting_catalog")]
mod crafting_catalog;
#[cfg(feature = "credits")]
mod credits;
#[cfg(feature = "ddui")]
mod ddui;
#[cfg(all(feature = "script", feature = "block_server"))]
mod deep_types;
#[cfg(feature = "deferred_settings")]
mod deferred_settings;
mod determinism;
mod determinism_link;
mod diagnostic_ids;
#[cfg(feature = "dialogue")]
mod dialogue;
#[cfg(feature = "dimension")]
mod dimension;
mod duplicates;
#[cfg(feature = "entity_client")]
mod entity_client;
#[cfg(feature = "entity_client_atomic")]
mod entity_client_atomic;
#[cfg(feature = "entity_server")]
mod entity_server;
mod escapes;
#[cfg(feature = "feature")]
mod feature;
#[cfg(feature = "feature_rules")]
mod feature_rules;
#[cfg(feature = "flipbooks")]
mod flipbooks;
#[cfg(feature = "fog")]
mod fog;
#[cfg(feature = "font")]
mod font;
#[cfg(feature = "function")]
mod function;
#[cfg(feature = "geometry")]
mod geometry;
#[cfg(feature = "item")]
mod item;
#[cfg(feature = "jigsaw")]
mod jigsaw;
#[cfg(feature = "json_ui")]
mod json_ui;
#[cfg(all(feature = "lang", feature = "languages"))]
mod lang_languages;
mod link;
mod loader;
#[cfg(feature = "loading_messages")]
mod loading_messages;
#[cfg(feature = "loot")]
mod loot;
#[cfg(feature = "material")]
mod material;
#[cfg(feature = "music")]
mod music;
#[cfg(feature = "music_definitions")]
mod music_definitions;
mod non_finite;
#[cfg(feature = "full")]
mod one_finding_per_number;
mod pack;
#[cfg(feature = "particle")]
mod particle;
#[cfg(feature = "persona")]
mod persona;
#[cfg(feature = "poi")]
mod poi;
#[cfg(feature = "recipe")]
mod recipe;
#[cfg(feature = "full")]
mod rejected_winner;
#[cfg(feature = "render_controller")]
mod render_controller;
#[cfg(feature = "script")]
mod script_bundle;
#[cfg(all(feature = "script", feature = "server_config"))]
mod script_module;
#[cfg(feature = "shifts")]
mod shifts;
#[cfg(feature = "skin")]
mod skin;
#[cfg(feature = "sound_bindings")]
mod sound_bindings;
#[cfg(feature = "sound_definitions_client")]
mod sound_definitions_client;
#[cfg(feature = "sound_definitions_server")]
mod sound_definitions_server;
#[cfg(feature = "sound_file")]
mod sound_file;
#[cfg(feature = "spawn_groups")]
mod spawn_groups;
#[cfg(feature = "spawn_rules")]
mod spawn_rules;
#[cfg(feature = "splashes")]
mod splashes;
mod strict_maps;
#[cfg(feature = "structure")]
mod structure;
#[cfg(feature = "texture_atlas")]
mod texture_atlas;
#[cfg(feature = "texture_list")]
mod texture_list;
#[cfg(all(
    feature = "texture_set",
    feature = "texture_file",
    feature = "texture_atlas",
    feature = "texture_list",
    feature = "flipbooks",
))]
mod texture_set;
#[cfg(feature = "texture_ui_info")]
mod texture_ui_info;
#[cfg(feature = "trade")]
mod trade;
#[cfg(feature = "full")]
mod unknown_members;
#[cfg(feature = "voxel_shape")]
mod voxel_shape;
mod wide_integers;
#[cfg(feature = "full")]
mod writable;
mod writer;
mod writer_round_trip;
