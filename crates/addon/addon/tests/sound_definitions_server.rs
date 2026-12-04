//! The server sound definitions family (`bedrock_addon::families::sound_definitions_server`,
//! the behaviour pack's `sounds/sound_definitions.json`): every row of the fixtures and every
//! rule of the file, at the one stable slice 1.26.60 of 1.26.60. No vanilla file exists, so
//! every input is written here from the schemas.

#![allow(clippy::float_cmp, reason = "the readers give exact values")]
#![cfg(feature = "sound_definitions_server")]

#[path = "../../families/sound_definitions_server/tests/sound_definitions_server/common.rs"]
mod common;

#[path = "sound_definitions_server/stack.rs"]
mod stack;

#[path = "common/in_files.rs"]
mod in_files;
