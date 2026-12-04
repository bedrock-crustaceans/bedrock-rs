//! The client sound definitions (the resource pack's `sounds/sound_definitions.json`) out of a
//! pack stack: what a stack makes of the copies of the file. The document on its own is tested in the
//! family's own crate, what the link pass says of the sound files it names in the `link` binary.

#![allow(clippy::float_cmp, reason = "the readers give exact values")]

mod common;
mod parse;
mod rules;
use crate::common::sound_packs;
mod stack;
mod upgrade;
mod versions;
