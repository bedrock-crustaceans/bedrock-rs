//! `AppData`: the files of the game's own definitions folders, held in memory.

use bedrock_addon_core::load::AppData;
use bedrock_addon_core::pack_identity::PackPath;

#[test]
fn app_data_directories_are_the_four_definitions_folders() {
    // The families attachable, feature, feature_rules and
    // spawn_groups place them under the app's `definitions/` folder.
    assert_eq!(
        AppData::DIRECTORIES,
        [
            "definitions/attachables",
            "definitions/features",
            "definitions/feature_rules",
            "definitions/spawn_groups",
        ]
    );
}

#[test]
fn app_data_from_files_keeps_every_file_sorted_bytewise() {
    let data = AppData::from_files([
        (
            PackPath::from_static("definitions/spawn_groups/raid_group_2.json"),
            &b"two"[..],
        ),
        (
            PackPath::from_static("definitions/attachables/bow.json"),
            &b"bow"[..],
        ),
        (
            PackPath::from_static("definitions/spawn_groups/raid_group_1.json"),
            &b"one"[..],
        ),
    ]);
    assert_eq!(data.len(), 3);
    let paths: Vec<&str> = data.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "definitions/attachables/bow.json",
            "definitions/spawn_groups/raid_group_1.json",
            "definitions/spawn_groups/raid_group_2.json",
        ]
    );
    assert_eq!(
        data.get(&PackPath::from_static("definitions/attachables/bow.json"))
            .map(|bytes| &bytes[..]),
        Some(&b"bow"[..])
    );
}

#[test]
fn app_data_files_under_a_directory_are_its_descendants_only() {
    let data = AppData::from_files([
        (
            PackPath::from_static("definitions/features/a.json"),
            &b"a"[..],
        ),
        (
            PackPath::from_static("definitions/features/sub/b.json"),
            &b"b"[..],
        ),
        (
            PackPath::from_static("definitions/feature_rules/c.json"),
            &b"c"[..],
        ),
    ]);
    let under: Vec<&str> = data
        .files_under("definitions/features")
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(
        under,
        [
            "definitions/features/a.json",
            "definitions/features/sub/b.json"
        ]
    );
}

#[test]
fn app_data_from_files_keeps_the_last_copy_of_a_path() {
    let data = AppData::from_files([
        (
            PackPath::from_static("definitions/features/a.json"),
            vec![1],
        ),
        (
            PackPath::from_static("definitions\\features/a.json"),
            vec![2],
        ),
    ]);
    assert_eq!(data.len(), 1);
    assert_eq!(
        data.get(&PackPath::from_static("definitions/features/a.json"))
            .map(|bytes| bytes.to_vec()),
        Some(vec![2])
    );
}

#[test]
fn empty_app_data_is_the_default() {
    let data = AppData::default();
    assert!(data.is_empty());
    assert_eq!(data.iter().count(), 0);
}
