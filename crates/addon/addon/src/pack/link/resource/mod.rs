//! The link rules of the resource data.
//!
//! Four parts, run in the order of the rows: the client block data (`blocks.json`, block
//! culling), the atlases and their textures, the client biomes with the render settings, and
//! the effects and texts (particles, sounds, loading messages, fonts).

rules! {
    // The client block data.
    mod block_culling needs ["block_server", "block_culling"];
    mod block_culling_geometry needs ["block_server", "block_culling", "geometry"];
    mod block_client_sound needs ["block_client", "sound_bindings"];
    mod block_client needs ["block_client", any["block_server", "sound_bindings"]];
    mod block_client_block needs ["block_server", "block_client"];
    mod block_client_texture needs ["block_server", "block_client", "texture_atlas"];
    mod told needs any[
        ["block_server", "block_client"],
        ["block_server", "block_culling"],
        ["block_client", "sound_bindings"],
    ];

    // The atlases and textures.
    mod flipbooks_texture needs ["flipbooks", "texture_atlas", "texture_file"];
    mod item_texture needs ["item", "texture_atlas"];
    mod texture_set_texture_file needs ["texture_set", "texture_file"];

    // The client biomes and the render settings.
    mod biome_render needs ["biome_server", "biome_client", "biome_client_legacy", "fog", "deferred_settings"];
    mod biome_sound needs ["biome_server", "biome_client", "sound_bindings"];
    mod biome_client_biome needs ["biome_server", "biome_client"];
    mod render_block needs ["deferred_settings", "block_server"];
    mod render_texture needs ["deferred_settings", "texture_file", "texture_set"];

    // The effects and the texts.
    mod music_definitions_sound_definitions needs ["music_definitions", "sound_definitions_client"];
    mod particle needs ["particle"];
    mod particle_block needs ["particle", "block_server"];
    mod particle_render needs ["particle", "material"];
    mod particle_sound needs ["particle", "sound_bindings"];
    mod particle_texture needs ["particle", "texture_atlas", "texture_file", "texture_set"];
    mod sound_definitions_server_sound_definitions needs [
        "sound_definitions_server",
        "sound_definitions_client",
    ];
    mod sound_definitions_sound_file needs ["sound_definitions_client", "sound_file"];
    mod sound_bindings_sound_definitions needs ["sound_bindings", "sound_definitions_client"];
    mod ui needs ["font"];
    mod ui_text needs ["loading_messages", "lang", "languages"];

    /// The rules of the client block data.
    run blocks() =
        block_client_block::keys,
        block_client_texture::run,
        block_client_sound::run,
        block_client_block::exponents,
        block_client_block::tessellation,
        block_culling::culling_names,
        block_culling_geometry::run,
        block_culling::culling_layers;

    /// The rules of the atlases and textures.
    run textures() =
        item_texture::run,
        flipbooks_texture::run,
        texture_set_texture_file::run;

    /// The rules of the client biomes and the render settings.
    run biomes() =
        biome_client_biome::run,
        biome_render::run,
        biome_sound::run,
        biome_render::legacy_fogs,
        biome_client_biome::water + ["biome_client_legacy"],
        biome_render::fog_overrides,
        render_texture::run,
        render_block::run;

    /// The rules of the effects and the texts.
    run effects() =
        particle_render::run,
        particle_texture::run,
        particle::own_events,
        particle_block::run,
        particle::effects,
        particle_sound::run,
        sound_definitions_server_sound_definitions::run,
        sound_bindings_sound_definitions::run,
        music_definitions_sound_definitions::run,
        sound_definitions_sound_file::run,
        ui_text::run,
        ui::run;
}

pub(super) fn run(cx: &super::LinkCx<'_>, out: &mut super::Findings) {
    blocks(cx, out);
    textures(cx, out);
    biomes(cx, out);
    effects(cx, out);
}
