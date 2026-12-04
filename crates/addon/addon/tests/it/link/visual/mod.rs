//! The link tests of the client visuals: one module per rule of `src/pack/link/visual/`, each
//! built with the families the rule needs. The worlds are built from literals in `common`.

mod common;

#[cfg(any(
    feature = "entity_client",
    feature = "entity_client_atomic",
    feature = "attachable"
))]
mod user;

#[cfg(all(
    feature = "animation",
    feature = "animation_controller",
    any(
        feature = "entity_client",
        feature = "entity_client_atomic",
        feature = "attachable"
    )
))]
mod user_animation;
#[cfg(all(
    feature = "geometry",
    any(
        feature = "entity_client",
        feature = "entity_client_atomic",
        feature = "attachable"
    )
))]
mod user_geometry;
#[cfg(all(
    feature = "particle",
    any(
        feature = "entity_client",
        feature = "entity_client_atomic",
        feature = "attachable"
    )
))]
mod user_particle;
#[cfg(all(
    feature = "render_controller",
    feature = "material",
    any(
        feature = "entity_client",
        feature = "entity_client_atomic",
        feature = "attachable"
    )
))]
mod user_render;
#[cfg(all(
    feature = "sound_definitions_client",
    any(feature = "entity_client", feature = "entity_client_atomic")
))]
mod user_sound;
#[cfg(all(
    feature = "texture_atlas",
    feature = "texture_file",
    feature = "texture_set",
    any(
        feature = "entity_client",
        feature = "entity_client_atomic",
        feature = "attachable"
    )
))]
mod user_texture;

#[cfg(all(feature = "entity_client", feature = "entity_server"))]
mod entity;

#[cfg(all(feature = "attachable", feature = "entity_client"))]
mod attachable_entity_client;
#[cfg(all(feature = "attachable", feature = "item"))]
mod attachable_item;

#[cfg(all(
    feature = "animation",
    feature = "animation_controller",
    any(feature = "entity_client", feature = "entity_client_atomic")
))]
mod animation_entity;
#[cfg(all(
    feature = "render_controller",
    feature = "material",
    any(
        feature = "entity_client",
        feature = "entity_client_atomic",
        feature = "attachable"
    )
))]
mod render_user;
