//! The link tests of the behaviour-pack content: one module per rule module of
//! `src/pack/link/content/`, each built with the families its rule needs. A test of a rule that
//! a missing family turns off is in the module of the rule whose families remain. Every world
//! is built in the test from literals; a rule is tested on a target a pack defines, one the
//! game has, one nothing defines, and on each normalisation of the name its member is read
//! with.

mod common;

// The blocks.
#[cfg(feature = "block_server")]
mod block;
#[cfg(all(feature = "block_server", feature = "geometry"))]
mod block_geometry;
#[cfg(all(feature = "block_server", feature = "item"))]
mod block_item;
#[cfg(all(feature = "block_server", feature = "loot"))]
mod block_loot;
#[cfg(all(feature = "block_server", feature = "lang", feature = "languages"))]
mod block_text;
#[cfg(all(feature = "block_server", feature = "texture_atlas"))]
mod block_texture;
#[cfg(all(feature = "block_server", feature = "voxel_shape"))]
mod block_voxel_shape;

// The items and the crafting catalogue.
#[cfg(feature = "item")]
mod item;
#[cfg(all(feature = "item", feature = "block_server"))]
mod item_block;
#[cfg(all(feature = "item", feature = "entity_server"))]
mod item_entity;
#[cfg(all(
    feature = "item",
    feature = "sound_definitions_client",
    feature = "sound_bindings"
))]
mod item_sound;
// The rule needs `crafting_catalog`, `lang` and `languages`; without the text families the
// module holds the test that no group name is checked.
#[cfg(feature = "crafting_catalog")]
mod crafting_catalog_text;

// The loot tables.
#[cfg(feature = "loot")]
mod loot;
#[cfg(all(feature = "loot", feature = "entity_server"))]
mod loot_entity;
#[cfg(all(feature = "loot", feature = "item"))]
mod loot_item;

// The recipes and the trade tables. Each rule needs a second family; without it the module
// holds the test that nothing is told.
#[cfg(feature = "recipe")]
mod recipe_block;
#[cfg(feature = "recipe")]
mod recipe_item;
#[cfg(feature = "trade")]
mod trade_item;

// The game's own files.
#[cfg(all(
    feature = "loot",
    feature = "recipe",
    feature = "trade",
    feature = "item"
))]
mod corpus;
