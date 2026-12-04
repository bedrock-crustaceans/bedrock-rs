//! UI side files over the game's own files: every `textures/ui/**/*.json` of the resource
//! packs of the client installs and of the sample packs loads through the `Driver` into
//! `rp.texture_ui_infos()` without an error, one path each.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::texture_ui_info::`; without the variable every test skips.

use std::path::Path;

use crate::common::client_resources::{
    client_install, exactly, files_below, has_extension, one_resource_pack, pack_dirs, tally,
};
use crate::common::game_files;

/// The side files on disk below the `textures/ui` folder of `dir`.
fn side_files_on_disk(dir: &Path) -> usize {
    files_below(&dir.join("textures/ui"))
        .iter()
        .filter(|name| has_extension(name, "json"))
        .count()
}

/// `side_files`: the paths that have a side file; `packs`: the resource packs of the install.
fn check_client(source: &str, root: &Path, side_files: usize, packs: usize) {
    let dirs = pack_dirs(root);
    let set = client_install(root);
    let infos = set.resource.texture_ui_infos();
    let counts = tally("ui side files", infos.diagnostics());
    let on_disk: usize = dirs.iter().map(|dir| side_files_on_disk(dir)).sum();
    assert_eq!(
        (infos.iter().count(), on_disk, dirs.len()),
        (side_files, side_files, packs),
        "{source}: side-file paths, files on disk, packs: no path has two copies"
    );
    assert!(infos.rejected().is_empty(), "{source}");
    // The one side file without an image is an `IgnoredFile` information.
    exactly(&counts, &[("core/ignored_file (info)", 1)], source);
}

#[test]
fn client_install_b_side_files_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_client("client install B", &root, 390, 72);
}

#[test]
fn client_install_a_side_files_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_client("client install A", &root, 393, 78);
}

#[test]
fn sample_packs_side_files_load_without_errors() {
    let root = skip!(game_files::SAMPLE_PACKS);
    let dir = root.join("resource_pack");
    let set = one_resource_pack(&dir);
    let infos = set.resource.texture_ui_infos();
    let counts = tally("ui side files", infos.diagnostics());
    let on_disk = side_files_on_disk(&dir);
    assert_eq!(
        infos.iter().count(),
        on_disk,
        "every side file on disk loads"
    );
    assert!(infos.rejected().is_empty());
    assert_eq!(on_disk, 383, "side files");
    // The one side file without an image is an `IgnoredFile` information.
    exactly(&counts, &[("core/ignored_file (info)", 1)], "sample packs");
}
