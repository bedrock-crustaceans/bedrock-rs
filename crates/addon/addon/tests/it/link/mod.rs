//! The link pass, `StackSet::link`: its frame, one module per rule group (named as the groups
//! of `src/pack/link/` are), and the tests over a whole world. The helpers every module shares
//! are in `common`.

mod common;

mod frame;

mod content;
mod entity;
mod resource;
mod script;
mod visual;
mod world;

mod all_groups;
#[cfg(all(
    feature = "block_server",
    feature = "block_client",
    feature = "item",
    feature = "entity_server",
    feature = "entity_client",
    feature = "particle",
    feature = "material",
    feature = "texture_atlas",
    feature = "texture_file",
    feature = "flipbooks"
))]
mod partial_view;
mod rule_files;

// The names of the game's lists.
#[cfg(all(
    feature = "entity_server",
    feature = "recipe",
    feature = "feature",
    feature = "item",
    feature = "block_server"
))]
mod game_lists;

// The game's linked-asset validation suites.
// The suites hold the game's validator suite of 76 texts, which spans these families. Of
// them `block`, `item`, `entity` and `camera` are what its packs and `linked_packs` are
// written over (the last reads accessors that exist only with `camera` and `item`); the
// others each fail a suite when dropped alone (found one at a time). Recipe, dialogue, ui,
// text, geometry, animation and skin are not needed.
#[cfg(all(
    feature = "block_server",
    feature = "item",
    feature = "entity_server",
    feature = "aim_assist",
    feature = "camera",
    feature = "biome_server",
    feature = "biome_client",
    feature = "sound_definitions_client",
    feature = "sound_bindings",
    feature = "music",
    feature = "spawn_groups",
    feature = "spawn_rules",
    feature = "dimension",
    feature = "feature",
    feature = "feature_rules",
    feature = "jigsaw",
    feature = "trade",
    feature = "loot",
    feature = "texture_atlas",
    feature = "texture_file",
    feature = "texture_set",
    feature = "render_controller",
    feature = "fog",
    feature = "material",
    feature = "deferred_settings",
    feature = "particle",
    feature = "structure"
))]
mod linked_asset_validator;
