//! The server sound definitions (the behaviour pack's `sounds/sound_definitions.json`) out of a
//! pack stack: the registry across packs (its link rules are in the `link` binary). No vanilla file exists, so every
//! input is written here from the schemas. The document on its own is tested in the family's
//! own crate.

#![allow(clippy::float_cmp, reason = "the readers give exact values")]

mod common;

mod stack;

use crate::common::in_files;
