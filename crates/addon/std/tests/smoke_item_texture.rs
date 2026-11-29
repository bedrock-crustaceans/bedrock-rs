//! Item atlas smoke over the game's own files: the resource packs of the sample packs and of
//! the client installs load through `Driver` into `rp.texture_atlases()`, the item atlas of
//! each stack is built, and it has no error-level diagnostic.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std --test
//! smoke_item_texture`; without the variable every test skips.

#[macro_use]
mod common;

use std::path::Path;

use bedrock_addon::load::Collection;
use bedrock_addon::pack::{PackOrigin, StackSet};

use common::game_files;
use common::textures::{check, load, packs_with_file};

/// The file the smoke is about.
const FILE: &str = "textures/item_texture.json";

/// The packs of the resource stack that hold `FILE`.
fn stacked(stacks: &StackSet) -> usize {
    stacks.resource.texture_files().packs_with(FILE).count()
}

/// Loads the resource packs below `dir` and checks the item atlas of the stack.
fn smoke(source: &str, dir: &Path, origin: PackOrigin, warnings: &[(&str, usize)]) {
    let on_disk = packs_with_file(dir, FILE);
    assert!(
        on_disk > 0,
        "{source}: no pack below {} has {FILE}",
        dir.display()
    );
    let stacks = load(dir, origin, Collection::TextureAtlases);
    let in_stack = stacked(&stacks);
    let textures = stacks.resource.texture_atlases();
    let atlas = textures.item().expect("the stack builds an item atlas");
    assert_eq!(atlas.texture_name, "atlas.items");
    assert!(atlas.len() > 400, "{source}: {} tiles", atlas.len());
    let layers = textures.item_atlas.layers().len();
    check(
        source,
        &format!(
            "{on_disk} pack(s) with {FILE} on disk, {in_stack} in the stack, {layers} merged, {} tiles",
            atlas.len()
        ),
        textures.item_atlas.diagnostics(),
        warnings,
    );
    // Every copy of the stack is a layer of the merge.
    assert!(in_stack > 0, "{source}: the stack has the file");
    assert_eq!(
        layers, in_stack,
        "{source}: every copy of the stack is merged"
    );
}

#[test]
fn sample_packs_item_atlas_loads_without_errors() {
    let samples = skip!(game_files::SAMPLE_PACKS);
    smoke(
        "sample packs",
        &samples,
        PackOrigin::Package,
        // An atlas layer image that no pack has is an information of the crate's own: the game
        // accepts the entry without a word.
        &[],
    );
}

#[test]
fn client_install_b_item_atlas_loads_without_errors() {
    let client = skip!(game_files::CLIENT_INSTALL_B);
    smoke(
        "client install B",
        &client.join("resource_packs"),
        PackOrigin::Package,
        // An atlas layer image that no pack has is an information of the crate's own: the game
        // accepts the entry without a word.
        &[],
    );
}

#[test]
fn client_install_a_item_atlas_loads_without_errors() {
    let client = skip!(game_files::CLIENT_INSTALL_A);
    smoke(
        "client install A",
        &client.join("resource_packs"),
        PackOrigin::Package,
        // An atlas layer image that no pack has is an information of the crate's own: the game
        // accepts the entry without a word.
        &[],
    );
}
