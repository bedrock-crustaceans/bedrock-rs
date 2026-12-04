//! The BDS `config/` folder (`ScriptConfig`): each folder's `permissions.json`,
//! `variables.json` and `secrets.json`, the root's `commands.json`, the findings of reading
//! them, the configuration against a stack's script modules, and writing the files back.
//!
//! Most fixture rows are a server root under `tests/fixtures/script_config/<row>/` with the
//! findings it must give in `expected.toml`.

mod common;
mod parse;
mod rules;
mod stack;
mod versions;
mod write;
