//! The vanilla raid groups of the game's app data, through `bp.spawn_groups()`.

use std::path::PathBuf;

use bedrock_addon::families::spawn_groups::Difficulty;
use bedrock_addon::id::SpawnGroupId;
use bedrock_addon::pack::{Behavior, PackStack};
use bedrock_addon_test_support::corpus;

use super::common::{check_raid_group, groups, pack};

/// The raid groups vanilla spawns for a raid at `difficulty`: `minecraft:raid_group_<wave>`,
/// waves 0 up to 3, 5 or 7.
fn raid_waves(difficulty: Difficulty) -> Vec<SpawnGroupId> {
    let waves = match difficulty {
        Difficulty::Easy => 3,
        Difficulty::Normal => 5,
        Difficulty::Hard => 7,
        _ => 0,
    };
    (0..waves)
        .map(|wave| SpawnGroupId::parse(format!("minecraft:raid_group_{wave}")))
        .collect()
}

/// The seven vanilla groups from the corpus (`gdk-retail/definitions/spawn_groups`), or `None`
/// when `BEDROCK_ADDON_CORPUS` is not set.
fn vanilla_groups() -> Option<PackStack<Behavior>> {
    let Some(corpus) = std::env::var_os("BEDROCK_ADDON_CORPUS").map(PathBuf::from) else {
        corpus::skipped("the vanilla spawn groups", corpus::not_set(corpus::CORPUS));
        return None;
    };
    let dir = corpus.join("gdk-retail/definitions/spawn_groups");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        files.push((
            format!("definitions/spawn_groups/{name}"),
            std::fs::read(&path).unwrap(),
        ));
    }
    let files: Vec<(&str, Vec<u8>)> = files.iter().map(|(p, b)| (p.as_str(), b.clone())).collect();
    Some(groups(pack(vec![]), files))
}

#[test]
fn every_vanilla_raid_group_registers_without_a_finding() {
    let Some(stack) = vanilla_groups() else {
        return;
    };
    let registry = stack.spawn_groups();
    assert_eq!(registry.len(), 7);
    assert!(registry.rejected().is_empty());
    assert_eq!(
        registry.diagnostics().count(),
        0,
        "{:#?}",
        registry.diagnostics().collect::<Vec<_>>()
    );
    let counts: Vec<usize> = (0..7)
        .map(|g| {
            let id = SpawnGroupId::parse(format!("minecraft:raid_group_{g}"));
            let group = registry.get(&id).unwrap_or_else(|| panic!("{id:?}"));
            check_raid_group(group);
            group.spawn_rules().len()
        })
        .collect();
    assert_eq!(counts, [1, 2, 2, 2, 4, 3, 5]);
}

#[test]
fn every_raid_wave_of_every_difficulty_has_a_registered_group() {
    let Some(stack) = vanilla_groups() else {
        return;
    };
    let registry = stack.spawn_groups();
    for difficulty in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
        for id in raid_waves(difficulty) {
            assert!(registry.contains(&id), "{difficulty:?}: {id:?}");
        }
    }
}
