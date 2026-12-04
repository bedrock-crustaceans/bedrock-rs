//! Helpers shared by the driver crate's tests. `main.rs` declares the module first, with
//! `#[macro_use]`, so that `skip!` is in scope in every module after it.

pub mod client_resources;
#[macro_use]
pub mod game_files;
pub mod pairs;
pub mod strategies;
pub mod textures;
pub mod world;
