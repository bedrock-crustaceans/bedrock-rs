//! Skin packs over the game's own files: the three skin packs of a client install load against
//! their files. `custom` and `persona` list no skin; `vanilla` has ten, one of them with a
//! `type` that is neither `free` nor `paid` (an `InvalidValue` information). The sample packs
//! ship no `skins.json`.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::skin::`; without the variable every test skips.

use std::path::Path;

use bedrock_addon::document::Content;
use bedrock_addon::families::skin::SkinPack;
use bedrock_addon::load::LoadContext;
use bedrock_addon::storage::PackPath;

use crate::common::client_resources::{exactly, files_below, tally};
use crate::common::game_files;

fn check_skin_packs(source: &str, root: &Path) {
    for (pack, skin_count, findings) in [
        ("custom", 0, &[][..]),
        ("persona", 0, &[][..]),
        ("vanilla", 10, &[("core/invalid_value (info)", 1)][..]),
    ] {
        let dir = root.join("skin_packs").join(pack);
        let skins = std::fs::read(dir.join("skins.json"))
            .unwrap_or_else(|e| panic!("{source}: skin_packs/{pack}/skins.json: {e}"));
        let geometry = std::fs::read(dir.join("geometry.json")).ok();
        let paths = files_below(&dir);
        let all = SkinPack::parse(
            &PackPath::from_static("skins.json"),
            &skins,
            &LoadContext::detached(),
        )
        .unwrap_or_else(|rejected| panic!("{source}: {pack}: {:?}", rejected.diagnostics));
        let loaded = SkinPack::load(
            Some(&skins),
            geometry.as_deref(),
            paths.iter().map(String::as_str),
            &LoadContext::detached(),
        )
        .unwrap_or_else(|rejected| panic!("{source}: {pack}: {:?}", rejected.diagnostics));
        let counts = tally("skins", loaded.diagnostics().iter());
        let (written, kept) = (
            all.skins.as_ref().map_or(0, Vec::len),
            loaded.skins.as_ref().map_or(0, Vec::len),
        );
        assert_eq!(
            (written, kept),
            (skin_count, skin_count),
            "{source}: {pack}: every skin has its files: {counts:?}"
        );
        exactly(&counts, findings, &format!("{source}: skin_packs/{pack}"));
    }
}

#[test]
fn client_install_b_skin_packs_load_against_their_files() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_skin_packs("client install B", &root);
}

#[test]
fn client_install_a_skin_packs_load_against_their_files() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_skin_packs("client install A", &root);
}

#[test]
fn the_sample_packs_ship_no_skins_json() {
    let root = skip!(game_files::SAMPLE_PACKS);
    assert!(
        !root.join("resource_pack/skins.json").exists(),
        "the sample packs now ship skins.json: smoke it"
    );
}
