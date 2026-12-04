//! The biome family (`bedrock_addon::families::biome_server`): every row of its fixtures, the steps, the
//! chain, the validation rules, round trips, Molang and the stack's registry.

#![cfg(feature = "biome_server")]

#[path = "biome_server/chain.rs"]
mod chain;

#[path = "../../families/biome_server/tests/biome_server/common.rs"]
mod common;

#[path = "biome_server/engine.rs"]
mod engine;

#[path = "biome_server/rows.rs"]
mod rows;

#[path = "biome_server/rules.rs"]
mod rules;

#[path = "biome_server/stack.rs"]
mod stack;

#[path = "biome_server/stacks.rs"]
mod stacks;
