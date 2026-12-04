//! Credits over the game's own files: the game's own `credits/credits.json`, handed over with
//! the app data, loads through the `Driver` on a client install's resource stack without a
//! finding, and no pack carries a credits file the game reads. The sample packs ship no
//! `credits/`.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::credits::`; without the variable every test skips.

use std::path::Path;

use bedrock_addon::storage::PackPath;

use crate::common::client_resources::{client_install, exactly, one_resource_pack, tally};
use crate::common::game_files;

/// `sections`: the sections of the game's own credits.
fn check_credits(source: &str, root: &Path, sections: usize) {
    assert!(
        root.join("credits/credits.json").is_file(),
        "{source}: the game's own credits"
    );
    let set = client_install(root);
    let credits = set.resource.credits();
    let counts = tally("credits", credits.diagnostics());
    assert_eq!(credits.sections.len(), sections, "{source}");
    exactly(&counts, &[], source);
}

/// The one file the packs carry in vain is vanilla's `manifest_publish.json`, which nothing
/// reads: an `IgnoredFile` information of the stack. The starter seeds of the base-game packs
/// are the game's own.
fn check_files_in_vain(source: &str, root: &Path) {
    let set = client_install(root);
    let report = set.resource.report();
    let in_vain: Vec<&str> = report
        .iter()
        .filter(|d| d.code.id() == "core/ignored_file")
        .filter_map(|d| d.location.path.as_ref().map(PackPath::as_str))
        .filter(|path| {
            *path == bedrock_addon::families::credits::CREDITS_PATH
                || bedrock_addon::families::credits::APP_ONLY_FILES.contains(path)
                || path.starts_with("persona/")
        })
        .collect();
    assert_eq!(in_vain, ["manifest_publish.json"], "{source}");
}

#[test]
fn client_install_b_credits_load_without_a_finding() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_credits("client install B", &root, 22);
}

#[test]
fn client_install_a_credits_load_without_a_finding() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_credits("client install A", &root, 17);
}

#[test]
fn client_install_b_packs_carry_only_the_publish_manifest_in_vain() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_files_in_vain("client install B", &root);
}

#[test]
fn client_install_a_packs_carry_only_the_publish_manifest_in_vain() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_files_in_vain("client install A", &root);
}

#[test]
fn the_sample_packs_ship_no_credits_and_their_collection_is_silent() {
    let root = skip!(game_files::SAMPLE_PACKS);
    let dir = root.join("resource_pack");
    assert!(
        !dir.join("credits").exists(),
        "the sample packs now ship credits: smoke them"
    );
    let set = one_resource_pack(&dir);
    assert_eq!(set.resource.credits().diagnostics().count(), 0);
}
