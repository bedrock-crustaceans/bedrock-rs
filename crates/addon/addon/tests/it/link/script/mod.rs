//! The rules of scripting and pack settings. The library's group adds no finding to
//! `StackSet::link()`, by design (`src/pack/link/script/mod.rs`): most of its rules are rules
//! of the load, told once by the stack's `scripts()` collection, the stack's own report or the
//! reader of the file; the pass adds nothing. Three are over inputs that are no stack content
//! and are told outside `link()`: the configuration folders by
//! `ScriptConfig::unmatched_folders` over the stack's plugins, a command's permission level by
//! `ScriptConfig::parse`, and a saved setting by `pack::settings::unmatched_entries`.

#[cfg(feature = "script")]
mod common;
#[cfg(feature = "script")]
mod imports;
#[cfg(feature = "script")]
mod manifest;
mod pack_settings;
#[cfg(feature = "server_config")]
mod server_config;
#[cfg(feature = "script")]
mod told_by_the_load;
