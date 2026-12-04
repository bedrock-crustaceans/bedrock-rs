//! The link rules of world generation, the small behaviour-pack families and cameras: one
//! module per rule module of `src/pack/link/world/`, each built with the families its rule
//! needs. A test that a missing family turns a rule off is in the module of the rule whose
//! families remain. What these documents name that only the game resolves when it runs (or
//! that nothing checks) is pinned in the module of the family that names it.

mod common;

// The cameras.
#[cfg(feature = "aim_assist")]
mod aim_assist;
#[cfg(all(feature = "aim_assist", feature = "block_server"))]
mod aim_assist_block;
#[cfg(all(feature = "aim_assist", feature = "entity_server"))]
mod aim_assist_entity;
#[cfg(all(feature = "aim_assist", feature = "item"))]
mod aim_assist_item;

// The behaviour trees.
#[cfg(feature = "behavior_tree")]
mod behavior_tree;

// The biomes and the dimensions.
#[cfg(feature = "biome_server")]
mod biome;
#[cfg(all(feature = "biome_server", feature = "block_server"))]
mod biome_block;
// The rule needs `dimension` and `biome_server`; without the biome family the module holds the
// test that no default biome is checked.
#[cfg(feature = "dimension")]
mod dimension_biome;

// The features and the feature rules.
#[cfg(feature = "feature")]
mod feature;
#[cfg(all(feature = "feature", feature = "block_server"))]
mod feature_block;
#[cfg(all(feature = "feature_rules", feature = "feature"))]
mod feature_rules;
#[cfg(all(feature = "feature", feature = "structure"))]
mod feature_structure;

// The jigsaw documents.
#[cfg(feature = "jigsaw")]
mod jigsaw;
#[cfg(all(feature = "jigsaw", feature = "block_server"))]
mod jigsaw_block;
#[cfg(all(feature = "jigsaw", feature = "loot"))]
mod jigsaw_loot;
#[cfg(all(feature = "jigsaw", feature = "structure"))]
mod jigsaw_structure;

// The points of interest. The rule needs `poi` and `block_server`; without the block family
// the module holds the test that no block of a type is checked.
#[cfg(feature = "poi")]
mod poi_block;

// The structures. No rule reads a structure alone: `structure` holds what nothing checks and
// the test that without the block family no palette block is checked.
#[cfg(feature = "structure")]
mod structure;
#[cfg(all(feature = "structure", feature = "block_server"))]
mod structure_block;

// No rule reads these families: their modules hold what nothing checks.
#[cfg(feature = "dialogue")]
mod dialogue;
#[cfg(feature = "function")]
mod function;
