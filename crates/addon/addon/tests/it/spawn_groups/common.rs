//! What the spawn-group stack tests share: group documents, a behaviour pack, the registry of a
//! stack with app data, and the checks of the vanilla raid groups.

use bedrock_addon::families::spawn_groups::{Difficulty, SpawnGroup};
use bedrock_addon::load::{AppData, LoadOptions};
use bedrock_addon::pack::{Behavior, OpenOptions, Pack, PackOrigin, PackStack};
use bedrock_addon::storage::PackPath;

/// A group document for `id` with one condition of herd size `size`.
pub fn group(id: &str, version: &str, size: u32) -> Vec<u8> {
    format!(
        r#"{{"format_version": "{version}", "minecraft:spawn_groups": {{"description": {{"identifier": "{id}"}}, "conditions": [{{"minecraft:herd": {{"min_size": {size}, "max_size": {size}}}}}]}}}}"#
    )
    .into_bytes()
}

/// A behaviour pack with `files` besides its manifest.
pub fn pack(files: Vec<(&str, Vec<u8>)>) -> Pack {
    let manifest = format!(
        r#"{{"format_version": 2, "header": {{"name": "bp", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 26, 20]}}, "modules": [{{"type": "data", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
        uuid::Uuid::from_u128(1),
        uuid::Uuid::from_u128(1001),
    );
    let files = std::iter::once(("manifest.json", manifest.into_bytes()))
        .chain(files)
        .map(|(path, bytes)| (PackPath::new(path).expect("a pack path"), bytes));
    let options = OpenOptions {
        origin: PackOrigin::User,
        ..OpenOptions::default()
    };
    Pack::from_files(files, &options).expect("the pack opens")
}

/// The registry of a stack of `bp` with `app_data` (paths below the app-data root).
pub fn groups(bp: Pack, app_data: Vec<(&str, Vec<u8>)>) -> PackStack<Behavior> {
    let app_data = AppData::from_files(
        app_data
            .into_iter()
            .map(|(path, bytes)| (PackPath::new(path).expect("a path"), bytes)),
    );
    let options = LoadOptions {
        app_data: Some(app_data),
        ..LoadOptions::default()
    };
    PackStack::<Behavior>::of([bp], options).expect("a behaviour stack")
}

/// Vanilla's `raid_group_1.json` (GDK retail 1.26.45 `data/definitions/spawn_groups/`, byte-identical
/// in 1.26.20 and BDS 1.26.36), condensed to one line.
pub const RAID_GROUP_1: &str = r#"{"format_version": "1.11.0", "minecraft:spawn_groups": {"description": {"identifier": "minecraft:raid_group_1"}, "conditions": [{"minecraft:mob_event_filter": {"event": "minecraft:village_raid"}, "minecraft:distance_filter": {"min": 0, "max": 1024}, "minecraft:spawns_on_surface": {}, "minecraft:difficulty_filter": {"min": "easy", "max": "hard"}, "minecraft:herd": {"min_size": 3, "max_size": 3, "event": "minecraft:spawn_for_raid"}, "minecraft:permute_type": [{"weight": 100, "entity_type": "minecraft:pillager"}]}, {"minecraft:mob_event_filter": {"event": "minecraft:village_raid"}, "minecraft:distance_filter": {"min": 0, "max": 1024}, "minecraft:spawns_on_surface": {}, "minecraft:difficulty_filter": {"min": "easy", "max": "hard"}, "minecraft:herd": {"min_size": 2, "max_size": 2, "event": "minecraft:spawn_for_raid"}, "minecraft:permute_type": [{"weight": 100, "entity_type": "minecraft:vindicator"}]}]}}"#;

/// The checks every vanilla raid group passes.
pub fn check_raid_group(group: &SpawnGroup) {
    for rules in group.spawn_rules() {
        assert_eq!(
            (rules.spawn_distance_min, rules.spawn_distance_max),
            (0, 1024)
        );
        assert_eq!(
            (rules.difficulty_min, rules.difficulty_max),
            (Difficulty::Easy, Difficulty::Hard)
        );
        assert!(rules.surface_spawner);
        assert_eq!(rules.mob_event, "minecraft:village_raid");
        assert_eq!(rules.permutations.len(), 1);
        assert_eq!(rules.permutations[0].0, 100);
        assert_eq!(rules.herds.len(), 1);
        assert_eq!(rules.herds[0].min_size, rules.herds[0].max_size);
    }
}
