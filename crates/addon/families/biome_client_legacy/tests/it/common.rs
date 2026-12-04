//! What the `biomes_client.json` tests share: the pack context, the path a file is read from
//! and the fixture files.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::json;

/// A resource-pack context of a pack other than a base-game pack: the engine version, no
/// toggles, no world version.
pub fn context() -> LoadContext {
    LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        Some(MinEngineVersion::new(1, 26, 30)),
        false,
    )
}

/// The path every single-file test reads from.
pub fn path() -> PackPath {
    PackPath::from_static("biomes_client.json")
}

/// The fixture `<rest>` of the family's `tests/fixtures`.
pub fn fixture_dir(rest: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(rest)
}

/// A fixture file's text.
pub fn fixture(rest: &str) -> String {
    let path = fixture_dir(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A file with a `default` entry, a bare key (`plains`) and a namespaced one (`demo:marsh`).
pub const BARE_KEY: &str = r##"{"biomes": {
    "default": {"water_surface_color": "#44AFF5"},
    "plains": {"water_surface_color": "#112233", "fog_identifier": "minecraft:fog_plains"},
    "demo:marsh": {"water_surface_transparency": 0.5}
}}"##;

/// Vanilla's current `biomes_client.json`.
pub fn vanilla() -> String {
    fixture("vanilla/biomes_client.json")
}
