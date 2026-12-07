//! `pack::VANILLA_EXPERIMENTAL_PACKS` against the shipped pack folders: every row is the header
//! UUID of an experimental pack of its type in the 1.26.20 dev or the 1.26.45 retail build, or
//! (the Drop 4 rows) in the 1.26.60 install, or (the offhand parity and nether spawning rows)
//! in the 1.26.70 install. Needs `BEDROCK_ADDON_CORPUS`; skipped with a message without it; the
//! 1.26.60 rows need `BEDROCK_ADDON_VANILLA_1_26_60` and the 1.26.70 rows
//! `BEDROCK_ADDON_VANILLA_1_26_70`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use bedrock_addon::json::Value;
use bedrock_addon::load::Experiment;
use bedrock_addon::pack::{PackType, VANILLA_EXPERIMENTAL_PACKS};
use bedrock_addon_test_support::corpus;
use uuid::Uuid;

#[test]
fn the_experimental_packs_have_distinct_uuids() {
    let mut uuids: Vec<Uuid> = VANILLA_EXPERIMENTAL_PACKS
        .iter()
        .map(|(u, _, _)| *u)
        .collect();
    uuids.sort_unstable();
    uuids.dedup();
    assert_eq!(uuids.len(), VANILLA_EXPERIMENTAL_PACKS.len());
}

/// The Drop 4 rows are the header UUIDs of the 1.26.60 `experimental_y_2026_drop_4`
/// manifests, checked on every run; the install lookup below is the second check.
#[test]
fn the_drop_4_rows_are_the_shipped_manifests_uuids() {
    let rows: Vec<(Uuid, PackType)> = VANILLA_EXPERIMENTAL_PACKS
        .iter()
        .filter(|(_, _, experiment)| *experiment == Experiment::Y2026Drop4)
        .map(|(uuid, pack_type, _)| (*uuid, *pack_type))
        .collect();
    assert_eq!(
        rows,
        [
            (
                Uuid::from_u128(0x463a758b_b207_41d2_88ed_50b4bc034e03),
                PackType::Behavior
            ),
            (
                Uuid::from_u128(0xf3d96f1e_fec7_4c4c_8c8a_f63d7ab39218),
                PackType::Resource
            ),
        ]
    );
}

#[test]
fn the_behavior_packs_are_in_the_order_the_server_pushes_them() {
    let order: Vec<Experiment> = VANILLA_EXPERIMENTAL_PACKS
        .iter()
        .filter(|(_, pack_type, _)| *pack_type == PackType::Behavior)
        .map(|(_, _, experiment)| *experiment)
        .collect();
    assert_eq!(
        order,
        [
            Experiment::NextUpdate,
            Experiment::ExperimentalCreatorCameras,
            Experiment::MinecraftExplorer,
            Experiment::VillagerTradesRebalance,
            Experiment::SimplifiedSpawnRules,
            Experiment::VoxelShapes,
            // pushed after the voxel shapes pack in 1.26.70, where POI and Drop 4 are gone
            Experiment::OffhandParity,
            Experiment::NetherSpawningBalance,
            Experiment::Poi,
            // right after POI, as `initializeBehaviorStack` tests them
            Experiment::Y2026Drop4,
            Experiment::BrainPrototype,
            Experiment::Y2026Drop2,
            Experiment::Lwe,
            Experiment::Y2026Drop3,
        ]
    );
}

/// The header UUID of every manifest under `<build>/<behavior_packs|resource_packs>/*/`, and
/// the builds whose folder is not there.
fn shipped(corpus: &Path) -> (HashMap<(Uuid, PackType), PathBuf>, Vec<&'static str>) {
    let mut found = HashMap::new();
    let mut absent = Vec::new();
    for build in ["gdk-dev", "gdk-retail"] {
        if !corpus.join(build).is_dir() {
            absent.push(build);
            continue;
        }
        for (folder, pack_type) in [
            ("behavior_packs", PackType::Behavior),
            ("resource_packs", PackType::Resource),
        ] {
            let Ok(entries) = fs::read_dir(corpus.join(build).join(folder)) else {
                continue;
            };
            scan(entries, pack_type, &mut found);
        }
    }
    // The installs' own folders (the Drop 4 rows ship in 1.26.60, the offhand parity and nether
    // spawning rows in 1.26.70).
    for variable in [corpus::VANILLA_1_26_60, corpus::VANILLA_1_26_70] {
        let Some(install) = std::env::var_os(variable).map(PathBuf::from) else {
            continue;
        };
        for (folder, pack_type) in [
            ("behavior_packs", PackType::Behavior),
            ("resource_packs", PackType::Resource),
        ] {
            if let Ok(entries) = fs::read_dir(install.join(folder)) {
                scan(entries, pack_type, &mut found);
            }
        }
    }
    (found, absent)
}

/// The header UUID of each pack folder of `entries`, as `pack_type`, into `found`.
fn scan(entries: fs::ReadDir, pack_type: PackType, found: &mut HashMap<(Uuid, PackType), PathBuf>) {
    for entry in entries.flatten() {
        let manifest = entry.path().join("manifest.json");
        let Ok(text) = fs::read_to_string(&manifest) else {
            continue;
        };
        let Ok(value) = bedrock_addon::json::from_str_jsonc(&text) else {
            continue;
        };
        let header_uuid = value
            .as_object()
            .and_then(|root| root.get("header"))
            .and_then(Value::as_object)
            .and_then(|header| header.get("uuid"))
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok());
        if let Some(uuid) = header_uuid {
            found.insert((uuid, pack_type), entry.path());
        }
    }
}

#[test]
fn every_row_names_a_shipped_experimental_pack() {
    let Some(corpus) = std::env::var_os("BEDROCK_ADDON_CORPUS").map(PathBuf::from) else {
        corpus::skipped(
            "the experimental pack rows",
            corpus::not_set(corpus::CORPUS),
        );
        return;
    };
    let (shipped, absent) = shipped(&corpus);
    if shipped.is_empty() {
        corpus::skipped(
            "the experimental pack rows",
            format_args!("no gdk-dev or gdk-retail packs under {}", corpus.display()),
        );
        return;
    }
    // The Drop 4 pair ships only in 1.26.60 and the offhand parity and nether spawning packs
    // only in 1.26.70: each is looked up in its install when that is given, else left out with
    // a message.
    let installed = |variable| std::env::var_os(variable).is_some();
    let (drop_4, offhand_and_nether) = (
        installed(corpus::VANILLA_1_26_60),
        installed(corpus::VANILLA_1_26_70),
    );
    if !drop_4 {
        corpus::skipped("the Drop 4 rows", corpus::not_set(corpus::VANILLA_1_26_60));
    }
    if !offhand_and_nether {
        corpus::skipped(
            "the offhand parity and nether spawning rows",
            corpus::not_set(corpus::VANILLA_1_26_70),
        );
    }
    let missing: Vec<_> = VANILLA_EXPERIMENTAL_PACKS
        .iter()
        .filter(|(_, _, experiment)| match experiment {
            Experiment::Y2026Drop4 => drop_4,
            Experiment::OffhandParity | Experiment::NetherSpawningBalance => offhand_and_nether,
            _ => true,
        })
        .filter(|(uuid, pack_type, _)| !shipped.contains_key(&(*uuid, *pack_type)))
        .collect();
    if absent.is_empty() {
        assert!(missing.is_empty(), "rows with no shipped pack: {missing:?}");
    } else if !missing.is_empty() {
        // A row of a build that is not there cannot be told from a row no build ships.
        corpus::skipped(
            format_args!("the experimental pack rows {missing:?}"),
            format_args!("no {} under {}", absent.join(" or "), corpus.display()),
        );
    }
}
