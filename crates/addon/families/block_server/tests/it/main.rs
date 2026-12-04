//! The block family (`bedrock_addon_family_block_server`): reading a block document, its
//! format versions and upgrades, its rules, its Molang, writing it back and its network form.

mod common;
mod molang;
mod network;
mod parse;
mod rules;
mod upgrade;
mod versions;
mod write;
