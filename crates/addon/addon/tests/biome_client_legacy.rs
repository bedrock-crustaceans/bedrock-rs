//! The legacy `biomes_client.json` family (`bedrock_addon::families::biome_client_legacy`): the file
//! merged over the resource stack and read from the merged value.

#![cfg(feature = "biome_client_legacy")]

#[path = "biome_client_legacy/characterize.rs"]
mod characterize;
#[path = "biome_client_legacy/common.rs"]
mod common;
#[path = "biome_client_legacy/legacy.rs"]
mod legacy;
