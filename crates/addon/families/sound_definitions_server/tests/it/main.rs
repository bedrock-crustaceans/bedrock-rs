//! The server sound definitions family (the behaviour pack's `sounds/sound_definitions.json`) at
//! its one stable slice, 1.26.60: a document read on its own. No vanilla file exists, so every
//! input is written here from the schemas.

#![allow(clippy::float_cmp, reason = "the readers give exact values")]

mod common;
mod parse;
mod rules;
mod scalars;
mod versions;
mod write;
