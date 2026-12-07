//! The helpers several modules of the suite share, each built only with the features of the
//! modules that use it.

#[macro_use]
pub(crate) mod document_types;
pub(crate) mod fragments;
#[cfg(any(
    feature = "dimension",
    feature = "entity_client_atomic",
    feature = "feature_rules",
    feature = "sound_definitions_server",
    feature = "texture_ui_info",
    feature = "voxel_shape"
))]
pub(crate) mod in_files;
#[cfg(any(
    feature = "animation_controller",
    feature = "attachable",
    feature = "entity_client",
    feature = "entity_client_atomic"
))]
pub(crate) mod min_engine_stacks;
pub(crate) mod pack_specs;
#[cfg(any(
    feature = "behavior_tree",
    all(feature = "lang", feature = "languages"),
    feature = "render_controller"
))]
pub(crate) mod requests;
#[cfg(any(
    feature = "credits",
    feature = "font",
    feature = "loading_messages",
    feature = "splashes",
    feature = "texture_ui_info"
))]
pub(crate) mod resource_stacks;
pub(crate) mod responder;
#[cfg(any(
    feature = "music_definitions",
    feature = "sound_bindings",
    feature = "sound_definitions_client",
    feature = "sound_file"
))]
pub(crate) mod sound_packs;
#[cfg(feature = "full")]
pub(crate) mod two_packs;
