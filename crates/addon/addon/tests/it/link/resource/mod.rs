//! The link rules of the resource data: one module per rule module of
//! `src/pack/link/resource/`, each built with the families its rule needs. A test of a rule that
//! a missing family turns off is in the module of the rule it shows absent, or of the rule
//! whose families remain.

mod common;

// The client block data.
#[cfg(all(
    feature = "block_client",
    any(feature = "block_server", feature = "sound_bindings")
))]
mod block_client;
#[cfg(all(feature = "block_server", feature = "block_client"))]
mod block_client_block;
#[cfg(all(feature = "block_client", feature = "sound_bindings"))]
mod block_client_sound;
#[cfg(all(
    feature = "block_server",
    feature = "block_client",
    feature = "texture_atlas"
))]
mod block_client_texture;
#[cfg(all(feature = "block_server", feature = "block_culling"))]
mod block_culling;
#[cfg(all(
    feature = "block_server",
    feature = "block_culling",
    feature = "geometry"
))]
mod block_culling_geometry;

// The atlases and textures.
#[cfg(all(
    feature = "flipbooks",
    feature = "texture_atlas",
    feature = "texture_file"
))]
mod flipbooks_texture;
// The rule needs `item` and `texture_atlas`; without the atlas the module holds the test that
// no icon is checked.
#[cfg(feature = "item")]
mod item_texture;
#[cfg(all(feature = "texture_set", feature = "texture_file"))]
mod texture_set_texture_file;

// The client biomes and the render settings.
#[cfg(all(feature = "biome_server", feature = "biome_client"))]
mod biome_client_biome;
#[cfg(all(
    feature = "biome_server",
    feature = "biome_client",
    feature = "biome_client_legacy",
    feature = "fog",
    feature = "deferred_settings"
))]
mod biome_render;
#[cfg(all(
    feature = "biome_server",
    feature = "biome_client",
    feature = "sound_bindings"
))]
mod biome_sound;
// The rule needs `deferred_settings` and `block_server`; without the block family the module
// holds the test that no local light is checked.
#[cfg(feature = "deferred_settings")]
mod render_block;
// The rule needs `deferred_settings`, `texture_file` and `texture_set`; without the texture
// families the module holds the test that no caustics texture is checked.
#[cfg(feature = "deferred_settings")]
mod render_texture;

// The effects and the texts.
#[cfg(all(feature = "music_definitions", feature = "sound_definitions_client"))]
mod music_definitions_sound_definitions;
#[cfg(feature = "particle")]
mod particle;
#[cfg(all(feature = "particle", feature = "block_server"))]
mod particle_block;
#[cfg(all(feature = "particle", feature = "material"))]
mod particle_render;
#[cfg(all(feature = "particle", feature = "sound_bindings"))]
mod particle_sound;
#[cfg(all(
    feature = "particle",
    feature = "texture_atlas",
    feature = "texture_file",
    feature = "texture_set"
))]
mod particle_texture;
#[cfg(all(feature = "sound_bindings", feature = "sound_definitions_client"))]
mod sound_bindings_sound_definitions;
#[cfg(all(
    feature = "sound_definitions_server",
    feature = "sound_definitions_client"
))]
mod sound_definitions_server_sound_definitions;
#[cfg(all(feature = "sound_definitions_client", feature = "sound_file"))]
mod sound_definitions_sound_file;
#[cfg(feature = "font")]
mod ui;
// The rule needs `loading_messages`, `lang` and `languages`; without the language families the
// module holds the test that no tip is checked.
#[cfg(feature = "loading_messages")]
mod ui_text;
