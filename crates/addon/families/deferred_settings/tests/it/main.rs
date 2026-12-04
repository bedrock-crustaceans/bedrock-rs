//! The deferred renderer's settings (`bedrock_addon_family_deferred_settings`): its eight
//! payloads read, their format versions, the upgrade steps of their chains, the ranges their
//! members are held to, and their write-back.

mod common;
mod parse;
mod rules;
mod upgrade;
mod versions;
mod write;
