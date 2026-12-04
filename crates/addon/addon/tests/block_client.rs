//! The `blocks.json` family (`BlockClient`): its rules, the version gates, round trips and the
//! stack accessor.

#![cfg(feature = "block_client")]

#[path = "block_client/common.rs"]
mod common;
#[path = "block_client/fields.rs"]
mod fields;
#[path = "block_client/keys.rs"]
mod keys;
// The link rules of `blocks.json` read the block family or `sounds.json`.
#[cfg(any(feature = "block_server", feature = "sound_bindings"))]
#[path = "block_client/link.rs"]
mod link;
#[path = "pack/common.rs"]
mod pack_common;
#[path = "block_client/round_trip.rs"]
mod round_trip;
#[path = "block_client/stack.rs"]
mod stack;
#[path = "block_client/vanilla_packs.rs"]
mod vanilla_packs;
#[path = "block_client/version.rs"]
mod version;
