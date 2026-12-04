//! The integration tests of `bedrock_addon_std`, one target: the driver, its file-system
//! answers and readers over temporary directories, and the tests over the game's own files
//! (`smoke`, `full`, `vanilla_gate`), which skip without them.

#[macro_use]
mod common;

mod deep_documents;
mod driver;
mod driver_packs;
mod full;
mod io;
mod keys;
mod pack_settings;
mod package_includes;
mod read;
#[cfg(feature = "script")]
mod script_config;
mod small_stack;
mod smoke;
mod vanilla_gate;
mod world_order;
mod write;
