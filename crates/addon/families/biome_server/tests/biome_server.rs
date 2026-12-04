//! The biome family (`bedrock_addon::families::biome_server`): every row of its fixtures, the steps, the
//! chain, the validation rules, round trips, Molang and the stack's registry.

#[path = "biome_server/steps.rs"]
mod steps;

#[path = "biome_server/scalars.rs"]
mod scalars;

#[path = "biome_server/common.rs"]
mod common;

#[path = "biome_server/molang.rs"]
mod molang;

#[path = "biome_server/located.rs"]
mod located;
