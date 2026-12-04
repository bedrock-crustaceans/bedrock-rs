//! The block family (`bedrock_addon::families::block_server`): the fixture rows, the upgrade steps, the chain,
//! round trips, Molang, network NBT and the thin slice.

#![cfg(feature = "block_server")]

#[path = "../../families/block_server/tests/block_server/common.rs"]
mod common;

#[path = "block_server/stacks.rs"]
mod stacks;

#[path = "block_server/thin_slice.rs"]
mod thin_slice;
