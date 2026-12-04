//! The `sounds.json` (the resource pack's) out of a pack stack: what a stack makes of the copies
//! of the file, its `base` chains and its Molang. The document on its own is tested in the
//! family's own crate, what the link pass says of the sounds it binds in the `link` binary.

#![allow(clippy::float_cmp, reason = "the readers give exact values")]

// The crate's one protocol for cost tests, and this binary's one lock.
use bedrock_addon_core::test_cost as cost;

mod common;
mod molang;
mod parse;
mod rules;
mod scale;
use crate::common::sound_packs;
mod stack;
