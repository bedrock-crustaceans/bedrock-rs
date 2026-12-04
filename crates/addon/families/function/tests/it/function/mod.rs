//! Function files (`bedrock_addon_family_function::Function`, `.mcfunction`) read
//! one file at a time, by concern. Which pack's file wins is `bedrock_addon`'s.

mod parse;
mod rules;
mod versions;
mod write;
