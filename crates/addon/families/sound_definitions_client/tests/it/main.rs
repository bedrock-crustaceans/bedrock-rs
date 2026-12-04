//! The client sound definitions family (the resource pack's `sounds/sound_definitions.json`):
//! reading, the version chain and its upgrades, and writing back. The fixtures are in
//! `fixtures/`.

#![allow(clippy::float_cmp, reason = "the readers give exact values")]

mod common;
mod parse;
mod upgrade;
mod versions;
mod write;
