//! Splashes over the game's own files: vanilla's `splashes.json` and the copy of the `beta`
//! pack above it load through the `Driver` on a client install's resource stack, without an
//! error, and the pool is what the copies make of it. The sample packs ship no `splashes.json`.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::splashes::`; without the variable every test skips.

use std::path::Path;

use bedrock_addon::families::splashes::{SplashClient, splash_pool};

use crate::common::client_resources::{client_install, exactly, one_resource_pack, tally};
use crate::common::game_files;

/// The texts of vanilla's own list and the pool of the full game (`beta`'s copy replaces
/// vanilla's with its one text).
fn check_client(source: &str, root: &Path, vanilla_texts: usize, pool_size: usize) {
    let set = client_install(root);
    let splashes = set.resource.splashes();
    let counts = tally("splashes", splashes.diagnostics());
    let pool = splashes.texts();
    assert_eq!(
        splashes.layers().len(),
        2,
        "{source}: vanilla's splashes.json and beta's"
    );
    assert_eq!(
        pool,
        splash_pool(splashes.layers(), &SplashClient::default())
    );
    let lowest = splashes.layers().last().unwrap();
    assert_eq!(
        (lowest.texts().len(), pool.len()),
        (vanilla_texts, pool_size),
        "{source}: vanilla's own list, and the pool beta's copy leaves"
    );
    exactly(&counts, &[("core/splashes_replaced (info)", 1)], source);
}

#[test]
fn client_install_b_splashes_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_client("client install B", &root, 396, 1);
}

#[test]
fn client_install_a_splashes_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_client("client install A", &root, 395, 1);
}

#[test]
fn the_sample_packs_ship_no_splashes_and_their_collection_is_silent() {
    let root = skip!(game_files::SAMPLE_PACKS);
    let dir = root.join("resource_pack");
    assert!(
        !dir.join("splashes.json").exists(),
        "the sample packs now ship splashes.json: smoke it"
    );
    let set = one_resource_pack(&dir);
    assert_eq!(set.resource.splashes().diagnostics().count(), 0);
}
