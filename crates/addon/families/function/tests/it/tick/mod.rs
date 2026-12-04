//! The tick list (`bedrock_addon_family_function::TickList`,
//! `functions/tick.json`) read one file at a time, by concern. Merging the lists of a stack is
//! `bedrock_addon`'s.

mod parse;
mod versions;
mod write;
