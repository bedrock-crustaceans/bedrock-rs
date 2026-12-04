//! Molang as core holds it: the re-exported items, the field specs and their presets, the
//! version an expression is read at, the readers and writers of a Molang member, and the
//! load-time compile check.

mod api;
mod check;
mod corpus;
mod diagnostics;
mod fields;
mod list;
mod read;
mod spec_presets;
mod version;
mod write;
