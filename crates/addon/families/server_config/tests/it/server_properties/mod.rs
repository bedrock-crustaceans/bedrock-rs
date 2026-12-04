//! The BDS `server.properties` (`ServerProperties`): its line format, the script keys read from
//! it, the findings of both, writing it back, and the file the server ships.
//!
//! Most fixture rows are a server root under `tests/fixtures/server_properties/<row>/` with the
//! findings it must give in `expected.toml`.

mod common;
mod corpus;
mod parse;
mod rules;
mod write;
