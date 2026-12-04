//! The texture mapping over the game's own files: a client install's
//! `texture_backwards_compatibility_mapping.json`, which is no pack file, parses on its own
//! without a finding.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::legacy_path_mapping::`; without the variable every test skips.

use std::path::Path;

use bedrock_addon::document::Content;
use bedrock_addon::families::legacy_path_mapping::LegacyPathMapping;
use bedrock_addon::load::LoadContext;
use bedrock_addon::storage::PackPath;

use crate::common::client_resources::{exactly, tally};
use crate::common::game_files;

fn check_mapping(source: &str, root: &Path) {
    let mapping = root.join("texture_backwards_compatibility_mapping.json");
    let bytes = std::fs::read(&mapping).unwrap_or_else(|e| panic!("{source}: {e}"));
    let path = PackPath::from_static("texture_backwards_compatibility_mapping.json");
    let document = LegacyPathMapping::parse(&path, &bytes, &LoadContext::detached())
        .unwrap_or_else(|rejected| panic!("{source}: {:?}", rejected.diagnostics));
    let counts = tally("texture mapping", document.diagnostics().iter());
    exactly(&counts, &[], source);
}

#[test]
fn client_install_b_texture_mapping_parses_without_a_finding() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_mapping("client install B", &root);
}

#[test]
fn client_install_a_texture_mapping_parses_without_a_finding() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_mapping("client install A", &root);
}
