//! The client-biome family (`bedrock_addon::families::biome_client`): every row of its
//! fixtures, the steps, the chain, the validation rules, round trips and the stack's registry.

#[path = "biome_client/chain.rs"]
mod chain;
#[path = "biome_client/common.rs"]
mod common;
#[path = "biome_client/engine.rs"]
mod engine;
#[path = "biome_client/rows.rs"]
mod rows;
#[path = "biome_client/rules.rs"]
mod rules;
#[path = "biome_client/steps.rs"]
mod steps;

#[path = "biome_client/located.rs"]
mod located;
