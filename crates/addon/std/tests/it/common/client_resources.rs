//! What the smoke tests of a client's resource-side files share (`smoke::splashes`,
//! `loading_messages`, `credits`, `font`, `texture_ui_info`, `legacy_path_mapping`, `skin`):
//! the stacks of a client install, the one-pack stack of the sample packs, the findings counted
//! by code, and the files below a folder.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::load::{LoadOptions, StackOptions};
use bedrock_addon::pack::{OpenOptions, PackOrigin, PackStack, StackSet};
use bedrock_addon_std::{DirSource, Driver, Options};

use super::world::base_game_world;

/// The folders of the resource packs of a client install, sorted: for counting what is on disk.
pub fn pack_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root.join("resource_packs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|dir| dir.join("manifest.json").is_file())
        .collect();
    dirs.sort();
    dirs
}

/// The stacks of the client install at `root` with its app data (the game's own credits come
/// with the `definitions/` folders), every pack a base-game pack, the resource side in the
/// client's base-game order (`base_game_world`: the splash pool, the loading messages and the
/// fonts depend on it).
pub fn client_install(root: &Path) -> StackSet {
    let options = LoadOptions {
        app_data: Some(bedrock_addon_std::read_app_data(root).expect("the app data reads")),
        ..LoadOptions::default()
    };
    let mut driver_options = Options::default();
    driver_options.open.origin = PackOrigin::Package;
    let mut driver = Driver::new(driver_options).expect("a driver");
    let repository = driver
        .repository([
            DirSource::packs(root.join("behavior_packs"), PackOrigin::Package),
            DirSource::packs(root.join("resource_packs"), PackOrigin::Package),
        ])
        .expect("the repository");
    let world = base_game_world(&repository, &options);
    driver
        .load_stacks(repository.stacks(&world, options), StackOptions::default())
        .expect("the stacks load")
}

/// The stacks of the one resource pack at `dir`, loaded by the driver that opened it.
pub fn one_resource_pack(dir: &Path) -> StackSet {
    let options = LoadOptions::default();
    let mut driver = Driver::new(Options::default().with_open(OpenOptions {
        origin: PackOrigin::Package,
        ..OpenOptions::default()
    }))
    .unwrap();
    let pack = driver
        .pack_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e:?}", dir.display()));
    let set = StackSet {
        behavior: PackStack::of([], options.clone()).unwrap(),
        resource: PackStack::of([pack], options).unwrap(),
    };
    driver.load_stacks(set, StackOptions::default()).unwrap()
}

/// The findings counted by `code (severity)`; panics on an error-level one.
pub fn tally<'a>(
    what: &str,
    findings: impl Iterator<Item = &'a Diagnostic>,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    let mut errors = Vec::new();
    for finding in findings {
        if finding.severity == Severity::Error {
            errors.push(finding.to_string());
        }
        let key = format!("{} ({})", finding.code.id(), finding.severity);
        *counts.entry(key).or_default() += 1;
    }
    assert!(
        errors.is_empty(),
        "{what}: {} errors:\n{}",
        errors.len(),
        errors.join("\n")
    );
    counts
}

/// Requires the counted findings to be exactly `want`, `code (severity)` with its count.
#[track_caller]
pub fn exactly(counts: &BTreeMap<String, usize>, want: &[(&str, usize)], what: &str) {
    let want: BTreeMap<String, usize> = want
        .iter()
        .map(|(key, count)| ((*key).to_owned(), *count))
        .collect();
    assert_eq!(counts, &want, "{what}");
}

/// The files below `dir`, at any depth, as sorted paths relative to it.
pub fn files_below(dir: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.push(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// Whether `name` ends in `.{ext}`, the extension compared as written.
pub fn has_extension(name: &str, ext: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, found)| found == ext)
}
