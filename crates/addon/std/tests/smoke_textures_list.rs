//! Texture list smoke over the game's own files: the resource packs of the client installs load
//! through `Driver` into `rp.texture_lists()`, every pack's list is read, and none has an
//! error-level diagnostic. The sample packs ship the list under a name no client reads.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std --test
//! smoke_textures_list`; without the variable every test skips.

#[macro_use]
mod common;

use std::path::Path;

use bedrock_addon::load::Collection;
use bedrock_addon::pack::{PackOrigin, StackSet};

use common::game_files;
use common::textures::{check, load, packs_with_file};

/// The file the smoke is about.
const FILE: &str = "textures/textures_list.json";

/// The packs of the resource stack that hold `FILE`.
fn stacked(stacks: &StackSet) -> usize {
    stacks.resource.texture_files().packs_with(FILE).count()
}

/// Loads the resource packs below `dir` and checks the texture lists of the stack.
fn smoke(source: &str, dir: &Path, origin: PackOrigin, warnings: &[(&str, usize)]) {
    let on_disk = packs_with_file(dir, FILE);
    assert!(
        on_disk > 0,
        "{source}: no pack below {} has {FILE}",
        dir.display()
    );
    let stacks = load(dir, origin, Collection::TextureLists);
    let in_stack = stacked(&stacks);
    let textures = stacks.resource.texture_lists();
    let entries: usize = textures.lists.iter().map(|list| list.entries.len()).sum();
    let claims = textures.claims().len();
    check(
        source,
        &format!(
            "{on_disk} pack(s) with {FILE} on disk, {in_stack} in the stack, {} read, {entries} entries, {claims} claims",
            textures.lists.len()
        ),
        textures
            .lists
            .iter()
            .flat_map(|list| list.diagnostics().iter()),
        warnings,
    );
    // Every list of the stack is read, top pack first, and claims something.
    assert!(in_stack > 0, "{source}: the stack has the file");
    assert_eq!(
        textures.lists.len(),
        in_stack,
        "{source}: every list of the stack is read"
    );
    let order: Vec<_> = textures
        .lists
        .iter()
        .map(|list| list.origin().pack.index())
        .collect();
    assert!(order.is_sorted(), "{source}: top pack first: {order:?}");
    assert!(
        entries > 0 && claims >= entries / 2,
        "{source}: {entries} entries, {claims} claims"
    );
}

#[test]
fn sample_packs_ships_no_texture_list() {
    let samples = skip!(game_files::SAMPLE_PACKS);
    // The tree holds `textures/texture_list.json`, a name no client reads.
    assert_eq!(packs_with_file(&samples, FILE), 0);
    assert!(
        samples
            .join("resource_pack/textures/texture_list.json")
            .is_file()
    );
    eprintln!("The sample packs ship textures/texture_list.json, not {FILE}: nothing to load");
}

#[test]
fn client_install_b_texture_lists_load_without_errors() {
    let client = skip!(game_files::CLIENT_INSTALL_B);
    smoke(
        "client install B",
        &client.join("resource_packs"),
        PackOrigin::Package,
        // The 130 findings about `.png` entries and duplicates are informations of the crate's
        // own: the game reads the list without a word.
        &[],
    );
}

#[test]
fn client_install_a_texture_lists_load_without_errors() {
    let client = skip!(game_files::CLIENT_INSTALL_A);
    smoke(
        "client install A",
        &client.join("resource_packs"),
        PackOrigin::Package,
        // The 135 findings about `.png` entries and duplicates are informations of the crate's
        // own: the game reads the list without a word.
        &[],
    );
}
