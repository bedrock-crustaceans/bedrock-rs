//! `textures/ui/*.json`, the side files of UI images: the reader, the writer and the stack's
//! highest-pack rule.

#![cfg(feature = "texture_ui_info")]

#[path = "common/resource_stacks.rs"]
mod common;

#[path = "texture_ui_info/rows.rs"]
mod rows;

#[path = "common/in_files.rs"]
mod in_files;
