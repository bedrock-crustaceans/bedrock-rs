//! The structure family (`structures/**/*.mcstructure`, little-endian NBT): reading a file,
//! its versions, the findings of the load rules, building one in code, its identifiers, and
//! writing it back.

use bedrock_addon_core::test_cost as cost;

mod common;
mod construction;
mod identifiers;
mod parse;
mod rules;
mod upgrade;
mod versions;
mod write;
