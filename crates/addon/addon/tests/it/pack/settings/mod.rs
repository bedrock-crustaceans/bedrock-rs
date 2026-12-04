//! The saved pack settings (`bedrock_addon::pack::settings`): the saved files read by concern,
//! their upgrade and write-back, the values of one pack, the save algorithm, and the pack-setting
//! queries of Molang. The settings a manifest defines are the manifest crate's tests.

mod common;
#[cfg(feature = "molang")]
mod molang;
mod parse;
mod runtime;
mod save;
mod upgrade;
mod versions;
mod write;
