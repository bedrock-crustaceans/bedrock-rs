//! Flipbook smoke over the game's own files: the resource packs of the sample packs and
//! of the client installs load through `Driver` into `rp.flipbooks()`, the flipbooks of each
//! stack are merged, and they have no error-level diagnostic.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std --test
//! smoke_flipbook_textures`; without the variable every test skips.

#[macro_use]
mod common;

use std::path::Path;

use bedrock_addon::load::Collection;
use bedrock_addon::pack::{PackOrigin, StackSet};

use common::game_files;
use common::textures::{check, load, packs_with_file};

/// The file the smoke is about.
const FILE: &str = "textures/flipbook_textures.json";

/// The packs of the resource stack that hold `FILE`.
fn stacked(stacks: &StackSet) -> usize {
    stacks.resource.texture_files().packs_with(FILE).count()
}

/// Loads the resource packs below `dir` and checks the flipbooks of the stack.
fn smoke(source: &str, dir: &Path, origin: PackOrigin, warnings: &[(&str, usize)]) {
    let on_disk = packs_with_file(dir, FILE);
    assert!(
        on_disk > 0,
        "{source}: no pack below {} has {FILE}",
        dir.display()
    );
    let stacks = load(dir, origin, Collection::Flipbooks);
    let in_stack = stacked(&stacks);
    let flipbooks = stacks.resource.flipbooks();
    assert!(
        flipbooks.entries.len() > 70,
        "{source}: {} flipbooks",
        flipbooks.entries.len()
    );
    let layers = flipbooks.layers().len();
    check(
        source,
        &format!(
            "{on_disk} pack(s) with {FILE} on disk, {in_stack} in the stack, {layers} merged, {} flipbooks",
            flipbooks.entries.len()
        ),
        flipbooks.diagnostics(),
        warnings,
    );
    // Every copy of the stack is a layer of the merge, and every entry has a tile and an image.
    assert!(in_stack > 0, "{source}: the stack has the file");
    assert_eq!(
        layers, in_stack,
        "{source}: every copy of the stack is merged"
    );
    for entry in &flipbooks.entries {
        assert!(!entry.atlas_tile().is_empty(), "{source}: {entry:?}");
        assert!(!entry.flipbook_texture().is_empty(), "{source}: {entry:?}");
    }
}

#[test]
fn sample_packs_flipbooks_load_without_errors() {
    let samples = skip!(game_files::SAMPLE_PACKS);
    smoke("sample packs", &samples, PackOrigin::Package, &[]);
}

#[test]
fn client_install_b_flipbooks_load_without_errors() {
    let client = skip!(game_files::CLIENT_INSTALL_B);
    smoke(
        "client install B",
        &client.join("resource_packs"),
        PackOrigin::Package,
        &[],
    );
}

#[test]
fn client_install_a_flipbooks_load_without_errors() {
    let client = skip!(game_files::CLIENT_INSTALL_A);
    smoke(
        "client install A",
        &client.join("resource_packs"),
        PackOrigin::Package,
        &[],
    );
}
