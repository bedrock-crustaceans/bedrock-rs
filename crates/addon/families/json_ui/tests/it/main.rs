//! JSON UI (`ui/_ui_defs.json`, the files it lists, `ui/_global_variables.json`) of one pack,
//! by concern: reading the file kinds, the list and the definitions; the control-creation
//! findings; writing back.

#![allow(
    clippy::float_cmp,
    reason = "the values are read from JSON, not computed"
)]

mod common;
mod expected;
mod parse;
mod rules;
mod write;
