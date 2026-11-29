//! What the attachable tests share: resource-pack contexts, loading one file, finding
//! diagnostics by code and vanilla text, round trips and the fixture files. The in-memory
//! resource stacks are in `bedrock_addon`'s `tests/attachable/stacks.rs`.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_attachable::Attachable;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, line, lines, loaded, rejected, round_trip};

#[path = "../../../client_entity/tests/client_entity/diagnostics.rs"]
mod diagnostics;
pub use diagnostics::*;

/// The path the single-file tests load their document as; vanilla's texts name it.
pub const PATH: &str = "attachables/x.json";

/// The payload key of the documents: the first segment of the paths of their findings.
pub const PAYLOAD: &str = "minecraft:attachable";

/// Loads `text` as an attachable file.
pub fn attachable(text: &str, cx: &LoadContext) -> Result<Document<Attachable>, Rejected> {
    Attachable::parse(&PackPath::from_static(PATH), text.as_bytes(), cx)
}

/// [`attachable`] for a text written as a client entity's (`minecraft:client_entity` as the payload
/// key): the rules both share are tested once, in `addon/tests/common/entity_rules.rs`.
pub fn entity(text: &str, cx: &LoadContext) -> Result<Document<Attachable>, Rejected> {
    attachable(
        &text.replace("\"minecraft:client_entity\"", "\"minecraft:attachable\""),
        cx,
    )
}

/// An attachable document of `version` whose description is `description` (a JSON object).
pub fn doc(version: &str, description: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:attachable": {{"description": {description}}}}}"#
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

/// The fixture directory of `family` (`attachable`).
pub fn fixtures(family: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("item")
        .join(family)
}

/// A fixture file's text.
pub fn fixture(family: &str, name: &str) -> String {
    std::fs::read_to_string(fixtures(family).join(name))
        .unwrap_or_else(|e| panic!("{family}/{name}: {e}"))
}
