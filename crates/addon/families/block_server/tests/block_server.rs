//! The block family (`bedrock_addon::families::block_server`): the fixture rows, the upgrade steps, the chain,
//! round trips, Molang, network NBT and the thin slice.

#[path = "block_server/upgrade_steps.rs"]
mod upgrade_steps;

#[path = "block_server/places.rs"]
mod places;

#[path = "block_server/bounds.rs"]
mod bounds;

#[path = "block_server/unknown_severity.rs"]
mod unknown_severity;

#[path = "block_server/common.rs"]
mod common;

#[path = "block_server/chain.rs"]
mod chain;

#[path = "block_server/component_scalars.rs"]
mod component_scalars;

#[path = "block_server/explosion_scalars.rs"]
mod explosion_scalars;

#[path = "block_server/fallbacks.rs"]
mod fallbacks;

#[path = "block_server/legacy_reader.rs"]
mod legacy_reader;

#[path = "block_server/legacy_shell.rs"]
mod legacy_shell;

#[path = "block_server/members_of_ours.rs"]
mod members_of_ours;

#[path = "block_server/presence.rs"]
mod presence;

#[path = "block_server/replaced.rs"]
mod replaced;

#[path = "block_server/rows.rs"]
mod rows;

#[path = "block_server/rules.rs"]
mod rules;

#[path = "block_server/upgrade.rs"]
mod upgrade;

#[path = "block_server/latest.rs"]
mod latest;
