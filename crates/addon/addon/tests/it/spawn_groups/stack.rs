//! `bp.spawn_groups()`: only the app data's `definitions/spawn_groups/*.json`, file-name order,
//! the later file per identifier winning.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::id::SpawnGroupId;
use bedrock_addon::storage::PackPath;

use super::common::{RAID_GROUP_1, check_raid_group, group, groups, pack};

#[test]
fn groups_below_a_subfolder_of_the_app_data_folder_are_not_read() {
    let stack = groups(
        pack(vec![]),
        vec![
            (
                "definitions/spawn_groups/sub/x.json",
                group("x:sub", "1.11.0", 1),
            ),
            (
                "definitions/spawn_groups/top.json",
                group("x:top", "1.11.0", 1),
            ),
        ],
    );
    let registry = stack.spawn_groups();
    assert!(registry.contains(&SpawnGroupId::parse("x:top")));
    assert!(!registry.contains(&SpawnGroupId::parse("x:sub")));
    assert!(registry.rejected().is_empty());
}

#[test]
fn only_files_with_the_extension_json_are_read() {
    let stack = groups(
        pack(vec![]),
        vec![
            (
                "definitions/spawn_groups/a.JSON",
                group("x:upper", "1.11.0", 1),
            ),
            (
                "definitions/spawn_groups/a.json.bak",
                group("x:bak", "1.11.0", 1),
            ),
            (
                "definitions/spawn_groups/a.txt",
                group("x:txt", "1.11.0", 1),
            ),
        ],
    );
    let registry = stack.spawn_groups();
    assert!(registry.is_empty(), "{registry:#?}");
    assert!(registry.rejected().is_empty());
}

#[test]
fn the_later_file_wins_a_duplicate_identifier_and_the_earlier_is_told() {
    let stack = groups(
        pack(vec![]),
        vec![
            (
                "definitions/spawn_groups/b.json",
                group("minecraft:raid_group_1", "1.11.0", 2),
            ),
            (
                "definitions/spawn_groups/a.json",
                group("minecraft:raid_group_1", "1.11.0", 1),
            ),
        ],
    );
    let registry = stack.spawn_groups();
    let winner = registry
        .get(&SpawnGroupId::parse("minecraft:raid_group_1"))
        .unwrap();
    assert_eq!(
        winner.origin().path.as_str(),
        "definitions/spawn_groups/b.json"
    );
    assert_eq!(winner.spawn_rules()[0].herds[0].min_size, 2);
    let duplicates: Vec<_> = registry
        .diagnostics()
        .filter(|d| matches!(d.code.id(), "core/duplicate_identifier"))
        .collect();
    assert_eq!(duplicates.len(), 1);
    assert_eq!(duplicates[0].severity, Severity::Info);
    assert_eq!(
        duplicates[0].location.path.as_ref().map(PackPath::as_str),
        Some("definitions/spawn_groups/a.json")
    );
}

#[test]
fn a_refused_duplicate_does_not_replace_the_registered_group() {
    let stack = groups(
        pack(vec![]),
        vec![
            ("definitions/spawn_groups/a.json", group("x:g", "1.11.0", 1)),
            ("definitions/spawn_groups/b.json", group("x:g", "1.7.0", 2)),
        ],
    );
    let registry = stack.spawn_groups();
    let winner = registry.get(&SpawnGroupId::parse("x:g")).unwrap();
    assert_eq!(
        winner.origin().path.as_str(),
        "definitions/spawn_groups/a.json"
    );
    assert_eq!(registry.rejected().len(), 1);
    assert!(
        registry.rejected()[0]
            .diagnostics
            .iter()
            .any(|d| matches!(d.code.id(), "core/no_parser_for_version"))
    );
}

#[test]
fn spawn_groups_inside_a_pack_are_not_read() {
    let stack = groups(
        pack(vec![
            (
                "spawn_groups/raid_group_1.json",
                group("x:pack", "1.11.0", 1),
            ),
            (
                "definitions/spawn_groups/raid_group_1.json",
                group("x:pack2", "1.11.0", 1),
            ),
        ]),
        vec![],
    );
    let registry = stack.spawn_groups();
    assert!(registry.is_empty());
    assert!(registry.rejected().is_empty());
}

#[test]
fn a_group_without_conditions_is_not_registered_but_its_findings_are() {
    let stack = groups(
        pack(vec![]),
        vec![(
            "definitions/spawn_groups/a.json",
            br#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "x:empty"}}}"#.to_vec(),
        )],
    );
    let registry = stack.spawn_groups();
    assert!(!registry.contains(&SpawnGroupId::parse("x:empty")));
    assert!(registry.rejected().is_empty());
    assert!(
        registry
            .diagnostics()
            .any(|d| matches!(d.code.id(), "core/empty_document"))
    );
}

#[test]
fn vanilla_raid_group_1_registers_with_its_two_conditions() {
    let stack = groups(
        pack(vec![]),
        vec![(
            "definitions/spawn_groups/raid_group_1.json",
            RAID_GROUP_1.as_bytes().to_vec(),
        )],
    );
    let registry = stack.spawn_groups();
    let group = registry
        .get(&SpawnGroupId::parse("minecraft:raid_group_1"))
        .unwrap();
    assert!(group.diagnostics().is_empty(), "{:#?}", group.diagnostics());
    assert_eq!(group.spawn_rules().len(), 2);
    check_raid_group(group);
}
