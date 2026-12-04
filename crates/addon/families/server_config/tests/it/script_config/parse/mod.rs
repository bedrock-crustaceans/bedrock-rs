//! Reading the `config/` folder into a `ScriptConfig`, by file: the text of a file as JSON,
//! the folders and the files a driver could not open, `permissions.json` and its server-net
//! entry, `variables.json` and `secrets.json`, and the root's `commands.json`.

mod commands;
mod folders;
mod json;
mod net;
mod permissions;
mod variables;
