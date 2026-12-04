//! Saved pack settings over the game's own files: every `world_behavior_pack_settings.json` and
//! `global_resource_pack_settings.json` below the game's files reads without an error.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::pack_settings::`; without the variable the test skips.

use std::fs;
use std::path::{Path, PathBuf};

use bedrock_addon::pack::settings::{GLOBAL_FILE, WORLD_FILE};
use bedrock_addon_std::read_saved_settings;

use crate::common::game_files;

/// Every file named like a saved-settings file below `dir` (symlinks followed, at most 12
/// levels deep).
fn settings_files(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            if depth < 12 {
                settings_files(&path, depth + 1, found);
            }
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name == WORLD_FILE || name == GLOBAL_FILE)
        {
            found.push(path);
        }
    }
}

/// The vanilla smoke test: every `world_behavior_pack_settings.json` and
/// `global_resource_pack_settings.json` of the game's own files loads without an error. The
/// files are written by a client into worlds and its settings directory, which the game files
/// (packs and a server install) do not hold, so the count is expected to be 0; the test then
/// only says so.
#[test]
fn every_saved_settings_file_of_the_game_files_loads() {
    let mut found = Vec::new();
    let mut searched = 0;
    for entry in [
        game_files::SAMPLE_PACKS,
        game_files::SERVER_INSTALL,
        game_files::CLIENT_INSTALL_A,
        game_files::CLIENT_INSTALL_B,
        game_files::SPLIT_TREE,
    ] {
        let root = skip!(entry);
        searched += 1;
        settings_files(&root, 0, &mut found);
    }
    found.sort();
    eprintln!(
        "pack_settings smoke: {} saved-settings file(s) in {searched} game-file entries",
        found.len()
    );
    for path in &found {
        match read_saved_settings(path) {
            Ok(settings) => eprintln!("  {}: {} entries", path.display(), settings.settings.len()),
            Err(error) => panic!("{}: {error:?}", path.display()),
        }
    }
}
