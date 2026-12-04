//! The texture list family (`textures/textures_list.json`): one pack's list read through the
//! family's own loader, what the client does with it and its subpack's, what the pack claims
//! for preloading, the findings, and the list written back or generated.

mod claims;
mod common;
mod generate;
mod parse;
mod rules;
mod subpack;
mod write;
