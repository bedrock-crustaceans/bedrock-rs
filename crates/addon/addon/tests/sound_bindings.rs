//! The sounds.json family (`bedrock_addon::families::sound_bindings`, the resource pack's
//! `sounds.json`): every row of the fixtures and the rules of the file, the merge of the
//! block `base` chains, and round trips.

#![allow(clippy::float_cmp, reason = "the readers give exact values")]
#![cfg(feature = "sound_bindings")]

// The crate's one protocol for cost tests, and this binary's one lock.
use bedrock_addon_core::test_cost as cost;

#[path = "sound_bindings/bindings.rs"]
mod bindings;
#[path = "common/sound_packs.rs"]
mod common;
#[path = "sound_bindings/scale.rs"]
mod scale;
#[cfg(feature = "sound_definitions_client")]
#[path = "sound_bindings/sound_definitions.rs"]
mod sound_definitions;
#[path = "sound_bindings/stack.rs"]
mod stack;
