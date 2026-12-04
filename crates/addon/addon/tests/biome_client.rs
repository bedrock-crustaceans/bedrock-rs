//! The client-biome family (`bedrock_addon::families::biome_client`): every row of its
//! fixtures, the steps, the chain, the validation rules, round trips and the stack's registry.

#![cfg(feature = "biome_client")]

#[path = "../../families/biome_client/tests/biome_client/common.rs"]
mod common;
#[path = "biome_client/stack.rs"]
mod stack;
#[path = "biome_client/stacks.rs"]
mod stacks;
