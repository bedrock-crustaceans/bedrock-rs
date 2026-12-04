//! What the biome families share, defined once: `minecraft:biome` (behaviour packs) and
//! `minecraft:client_biome` (resource packs) are different documents that the game reads with
//! different rules, but their payload has the same frame; `biomes_client.json` shares only the
//! path of its findings.
//!
//! - [`environment`]: the beta document's `environment_attributes`, [`EnvironmentAttributes`],
//!   with its three attribute kinds and their operations.
//! - [`shell`]: the `{description, components}` payload object: one component's read re-rooted
//!   at its key ([`read_component`]), and the writers of the payload ([`payload_object`],
//!   [`beta_object`], [`write_components`]), generic over the family's description and
//!   component set.
//! - [`path`]: [`path::child`], the path of a member below another, a step of digits an array
//!   index, as the findings of all three biome families (`biome_server`, `biome_client`,
//!   `biome_client_legacy`) spell it.
//!
//! Each family keeps its own `Description`, the shells it reads the payload through (see
//! [`shell`] for why they are not here), its component enum and its game rules for the keys of
//! `components`.

pub mod environment;
pub mod path;
pub mod shell;

pub use environment::{
    BoolAttribute, BoolOperation, ColorAttribute, ColorOperation, EnvironmentAttributes,
    FloatAttribute, FloatOperation,
};
pub use shell::{
    Whole, beta_object, malformed, payload_object, read_component, read_row_of_struct_with,
    read_row_with, read_struct, write_components,
};
