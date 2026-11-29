//! What the client entity tests share: resource-pack contexts, loading one file, finding
//! diagnostics by code and vanilla text, round trips and the fixture files. The in-memory
//! resource stacks are in `bedrock_addon`'s `tests/client_entity/stacks.rs`.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_client_entity::ClientEntity;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, line, lines, loaded, rejected, round_trip};

#[path = "diagnostics.rs"]
mod diagnostics;
pub use diagnostics::*;

/// The path the single-file tests load their document as; vanilla's texts name it.
pub const PATH: &str = "entity/x.entity.json";

/// The payload key of the documents: the first segment of the paths of their findings.
pub const PAYLOAD: &str = "minecraft:client_entity";

/// Loads `text` as a client entity file.
pub fn entity(text: &str, cx: &LoadContext) -> Result<Document<ClientEntity>, Rejected> {
    ClientEntity::parse(&PackPath::from_static(PATH), text.as_bytes(), cx)
}

/// A client entity document of `version` whose description is `description` (a JSON object).
pub fn doc(version: &str, description: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:client_entity": {{"description": {description}}}}}"#
    )
}

/// A description of `demo:ghost` with `members` after the identifier.
pub fn ghost(version: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    doc(
        version,
        &format!(r#"{{"identifier": "demo:ghost"{comma}{members}}}"#),
    )
}

/// The fixture directory of `family` (`client_entity`, `atomic_client_entity`).
pub fn fixtures(family: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("entity")
        .join(family)
}

/// A fixture file's text.
pub fn fixture(family: &str, name: &str) -> String {
    std::fs::read_to_string(fixtures(family).join(name))
        .unwrap_or_else(|e| panic!("{family}/{name}: {e}"))
}
