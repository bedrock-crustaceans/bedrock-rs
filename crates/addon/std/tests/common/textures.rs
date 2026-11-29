//! What the texture smokes (`smoke_item_texture.rs`, `smoke_terrain_texture.rs`,
//! `smoke_textures_list.rs`, `smoke_flipbook_textures.rs`) share: which packs hold the file the
//! smoke is about, the resource stack loaded for it, and the findings pinned by code.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use std::collections::BTreeMap;
use std::path::Path;

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::load::{Collection, CollectionSet, LoadOptions, StackOptions};
use bedrock_addon::pack::{PackOrigin, StackSet};
use bedrock_addon_std::{DirSource, Driver, Options, Strategy};

use super::game_files;
use super::world::base_game_world;

/// The pack folders below `dir` that hold `file`.
pub fn packs_with_file(dir: &Path, file: &str) -> usize {
    std::fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|pack| pack.join(file).is_file())
            .count()
    })
}

/// The stacks of every pack below `dir`, with `collection` and the texture files loaded.
pub fn load(dir: &Path, origin: PackOrigin, collection: Collection) -> StackSet {
    let mut driver = Driver::new(Options::default().with_strategy(Strategy::Sequential)).unwrap();
    let repository = driver
        .repository([DirSource::packs(dir.to_path_buf(), origin)])
        .unwrap();
    let options = LoadOptions::default();
    let world = base_game_world(&repository, &options);
    driver
        .load_stacks(
            repository.stacks(&world, options),
            StackOptions {
                collections: CollectionSet::only([collection, Collection::TextureFiles]),
                ..StackOptions::default()
            },
        )
        .unwrap()
}

/// Prints the counts of `source` and its warnings by code, and asserts that none of
/// `findings` is an error.
pub fn check<'a>(
    source: &str,
    what: &str,
    findings: impl Iterator<Item = &'a Diagnostic>,
    expected: &[(&str, usize)],
) {
    let mut errors = Vec::new();
    let mut warnings: BTreeMap<&str, usize> = BTreeMap::new();
    for finding in findings {
        match finding.severity {
            Severity::Error => errors.push(finding.to_string()),
            Severity::Warning => *warnings.entry(finding.code.id()).or_default() += 1,
            _ => {}
        }
    }
    println!("{source}: {what}; warnings by code: {warnings:?}");
    assert!(
        errors.is_empty(),
        "{source}: {} error(s):\n{}",
        errors.len(),
        errors.join("\n")
    );
    // The tree's warnings by code, exactly: a game file that gains a warning fails the smoke.
    game_files::assert_warnings(source, &warnings, expected);
}
