//! Loading messages over the game's own files: vanilla's `loading_messages.json` and the copy
//! of the `beta` pack above it load through the `Driver` on a client install's resource stack,
//! without an error; the tips are the highest file's. The sample packs ship no
//! `loading_messages.json`.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::loading_messages::`; without the variable every test skips.

use std::path::Path;

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::loading_messages::MessageList;

use crate::common::client_resources::{client_install, exactly, one_resource_pack, tally};
use crate::common::game_files;

/// `tips`: the tips of the highest file (`beta`'s, which uses the legacy list), per list in
/// `MessageList::ALL`'s order.
fn check_client(source: &str, root: &Path, tips: [usize; 8]) {
    let set = client_install(root);
    let loading = set.resource.loading_messages();
    let counts = tally("loading messages", loading.diagnostics());
    let sizes: Vec<usize> = MessageList::ALL
        .iter()
        .map(|list| loading.tips(*list).len())
        .collect();
    assert_eq!(
        loading.layers().len(),
        2,
        "{source}: vanilla's loading_messages.json and beta's"
    );
    assert_eq!(sizes, tips, "{source}: the tips of the highest file");
    // `MissingRequiredField` informations for the two lists the `beta` file lacks: addons and
    // editor.
    exactly(
        &counts,
        &[("loading_messages/list_missing (info)", 2)],
        source,
    );
    let lowest = loading.layers().last().unwrap();
    assert!(
        lowest.tips(MessageList::Beginner).len() > 3,
        "{source}: vanilla's own tips"
    );
    assert!(
        lowest
            .diagnostics()
            .iter()
            .all(|d| d.severity < Severity::Warning),
        "{source}: vanilla's file: {:?}",
        lowest.diagnostics()
    );
}

#[test]
fn client_install_b_loading_messages_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_client("client install B", &root, [16, 16, 16, 16, 8, 0, 16, 0]);
}

#[test]
fn client_install_a_loading_messages_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_client("client install A", &root, [17, 17, 17, 17, 8, 0, 17, 0]);
}

#[test]
fn the_sample_packs_ship_no_loading_messages_and_their_collection_is_silent() {
    let root = skip!(game_files::SAMPLE_PACKS);
    let dir = root.join("resource_pack");
    assert!(
        !dir.join("loading_messages.json").exists(),
        "the sample packs now ship loading_messages.json: smoke it"
    );
    let set = one_resource_pack(&dir);
    assert_eq!(set.resource.loading_messages().diagnostics().count(), 0);
}
