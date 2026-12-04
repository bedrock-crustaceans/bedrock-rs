//! The save algorithm: which entries a save writes, keeps and prunes, and which file a pack's
//! values go to.

use bedrock_addon::diagnostic::Diagnostics;
use bedrock_addon::json::Value;
use bedrock_addon::pack::PackType;
use bedrock_addon::pack::settings::{
    FileState, PackSettings, SaveRefused, SavedSettings, SettingValue, Settings, SettingsFile,
};
use indexmap::IndexMap;
use uuid::Uuid;

use crate::pack::settings::common::*;

#[test]
fn only_behavior_and_resource_packs_have_a_settings_file() {
    assert_eq!(
        SettingsFile::for_pack_type(PackType::Behavior),
        Some(SettingsFile::World)
    );
    assert_eq!(
        SettingsFile::for_pack_type(PackType::Resource),
        Some(SettingsFile::Global)
    );
    for other in [
        PackType::Invalid,
        PackType::Addon,
        PackType::Cached,
        PackType::CopyProtected,
        PackType::PersonaPiece,
        PackType::Skins,
        PackType::WorldTemplate,
    ] {
        assert_eq!(SettingsFile::for_pack_type(other), None, "{other:?}");
    }
}

#[test]
fn the_settings_files_have_vanilla_s_names() {
    assert_eq!(
        SettingsFile::World.name(),
        "world_behavior_pack_settings.json"
    );
    assert_eq!(
        SettingsFile::Global.name(),
        "global_resource_pack_settings.json"
    );
}

#[test]
fn an_unknown_saved_name_is_gone_after_the_save() {
    let case = "unknown_saved_name";
    let world = saved(case);
    let mut d = Diagnostics::default();
    let settings = PackSettings::for_pack(
        &manifest(case),
        Some(&world),
        &SavedSettings::default(),
        &mut d,
    )
    .unwrap();
    let written_doc =
        SavedSettings::save(SettingsFile::World, &FileState::Read(world), [&settings])
            .unwrap()
            .expect("the entry changed");
    assert_eq!(written(&written_doc), expected(case));
}

#[test]
fn resource_packs_save_to_the_global_file_and_behavior_packs_to_the_world() {
    let case = "pack_type_routing";
    let resource = manifest(case);
    let behavior = manifest_file(case, "manifest_behavior.json");
    let world = SavedSettings::default();
    let global = saved(case);
    let mut d = Diagnostics::default();
    let mut resource_values =
        PackSettings::for_pack(&resource, Some(&world), &global, &mut d).unwrap();
    let mut behavior_values =
        PackSettings::for_pack(&behavior, Some(&world), &global, &mut d).unwrap();
    assert_eq!(
        resource_values.set("banana:slider", SettingValue::Float(4.0)),
        Ok(true)
    );
    assert_eq!(
        behavior_values.set("banana:toggle", SettingValue::Bool(true)),
        Ok(true)
    );
    let packs = [&resource_values, &behavior_values];
    let (resource, behavior) = (&resource, &behavior);
    let by_file = |file: SettingsFile| {
        packs
            .iter()
            .copied()
            .filter(|p| {
                let manifest = if p.pack_id() == PACK {
                    resource
                } else {
                    behavior
                };
                SettingsFile::for_pack_type(manifest.pack_type()) == Some(file)
            })
            .collect::<Vec<_>>()
    };
    let expected = expected(case);
    let expected = expected.as_object().unwrap();
    let global_doc = SavedSettings::save(
        SettingsFile::Global,
        &FileState::Missing,
        by_file(SettingsFile::Global),
    )
    .unwrap()
    .unwrap();
    assert_eq!(written(&global_doc), expected["global"]);
    let world_doc = SavedSettings::save(
        SettingsFile::World,
        &FileState::Missing,
        by_file(SettingsFile::World),
    )
    .unwrap()
    .unwrap();
    assert_eq!(written(&world_doc), expected["world"]);
}

/// A saved file with two entries for [`PACK`], and the later one.
fn two_entries_of_one_pack() -> (SavedSettings, Settings) {
    let mut first = entry_of(vec![("banana:slider", SettingValue::Float(2.0))]);
    first.last_used = Some(5);
    let mut later = entry_of(vec![("banana:old", SettingValue::Bool(true))]);
    later.last_used = Some(9);
    let previous = SavedSettings {
        settings: vec![first, later.clone()],
    };
    (previous, later)
}

#[test]
fn a_save_updates_the_first_entry_of_a_pack_and_keeps_a_later_one_untouched() {
    let (previous, later) = two_entries_of_one_pack();
    let document = SavedSettings::save(
        SettingsFile::Global,
        &FileState::Read(previous.clone()),
        [&changed_pack(PACK)],
    )
    .unwrap()
    .unwrap();
    // The global file is not over its limit, so the order stays.
    assert_eq!(document.settings.len(), 2);
    assert_eq!(
        document.settings[0].values["banana:slider"],
        SettingValue::Float(6.0)
    );
    assert_eq!(document.settings[0].last_used, Some(5));
    assert_eq!(document.settings[1], later);
}

/// Back at the default, only the first entry of the pack goes.
#[test]
fn a_save_back_at_the_default_drops_only_the_first_entry_of_a_pack() {
    let (previous, later) = two_entries_of_one_pack();
    let unchanged = PackSettings::new(
        PACK,
        &[slider(1.0, 10.0, 3.0)],
        None,
        &mut Diagnostics::default(),
    );
    let document = SavedSettings::save(
        SettingsFile::Global,
        &FileState::Read(previous),
        [&unchanged],
    )
    .unwrap()
    .unwrap();
    assert_eq!(document.settings, [later]);
}

#[test]
fn a_save_that_changes_nothing_writes_nothing() {
    let previous = SavedSettings {
        settings: vec![entry_of(vec![("banana:slider", SettingValue::Float(6.0))])],
    };
    for file in [SettingsFile::World, SettingsFile::Global] {
        assert_eq!(
            SavedSettings::save(
                file,
                &FileState::Read(previous.clone()),
                [&changed_pack(PACK)]
            ),
            Ok(None)
        );
    }
}

/// The packs the save was not given keep their entries.
#[test]
fn a_save_given_no_pack_writes_nothing() {
    let previous = SavedSettings {
        settings: vec![entry_of(vec![("banana:slider", SettingValue::Float(6.0))])],
    };
    assert_eq!(
        SavedSettings::save(SettingsFile::World, &FileState::Read(previous), []),
        Ok(None)
    );
}

#[test]
fn a_save_writes_exactly_the_changed_value() {
    let case = "save_only_diffs";
    let world = saved(case);
    let mut settings = world_values(&manifest(case), &world);
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(6.0)),
        Ok(true)
    );
    let document = SavedSettings::save(SettingsFile::World, &FileState::Read(world), [&settings])
        .unwrap()
        .unwrap();
    assert_eq!(written(&document), expected(case));
}

#[test]
fn a_value_set_back_to_its_default_leaves_a_file_with_no_entries() {
    let case = "back_to_default";
    let world = saved(case);
    let mut settings = world_values(&manifest(case), &world);
    settings
        .set("banana:slider", SettingValue::Float(6.0))
        .unwrap();
    let first = SavedSettings::save(SettingsFile::World, &FileState::Missing, [&settings])
        .unwrap()
        .expect("the first save writes");
    settings
        .set("banana:slider", SettingValue::Float(3.0))
        .unwrap();
    let second = SavedSettings::save(SettingsFile::World, &FileState::Read(first), [&settings])
        .unwrap()
        .expect("the second save writes");
    assert_eq!(written(&second), expected(case));
}

#[test]
fn a_save_without_a_change_or_a_file_writes_nothing() {
    let case = "no_change_no_file";
    let settings = world_values(&manifest(case), &SavedSettings::default());
    assert_eq!(
        SavedSettings::save(SettingsFile::World, &FileState::Missing, [&settings]),
        Ok(None)
    );
    assert_eq!(expected(case), Value::NULL);
}

#[test]
fn a_pack_of_labels_only_has_settings_and_saves_nothing() {
    let case = "label_only_pack";
    let settings = world_values(&manifest(case), &SavedSettings::default());
    assert!(settings.values().is_empty());
    assert_eq!(
        SavedSettings::save(SettingsFile::World, &FileState::Missing, [&settings]),
        Ok(None)
    );
    assert_eq!(expected(case), Value::NULL);
}

/// The game stamps a global entry's `last_used` with its clock when it saves; we have no clock
/// and keep the entry's own.
#[test]
fn the_world_file_gets_no_last_used_and_the_global_file_keeps_its_own() {
    let case = "world_no_timestamp";
    let expected = expected(case);
    let expected = expected.as_object().unwrap();
    let global = saved(case);
    let (mut resource, _) = global_values(case, &global);
    assert_eq!(
        resource.last_used(),
        5_120_331,
        "the saved entry's last_used"
    );
    resource
        .set("banana:slider", SettingValue::Float(8.0))
        .unwrap();
    let global_doc =
        SavedSettings::save(SettingsFile::Global, &FileState::Read(global), [&resource])
            .unwrap()
            .unwrap();
    assert_eq!(written(&global_doc), expected["global"]);
    let world = saved_file(case, "saved_world.json");
    let mut behavior = world_values(&manifest_file(case, "manifest_behavior.json"), &world);
    behavior
        .set("banana:slider", SettingValue::Float(8.0))
        .unwrap();
    let world_doc = SavedSettings::save(SettingsFile::World, &FileState::Read(world), [&behavior])
        .unwrap()
        .unwrap();
    assert_eq!(written(&world_doc), expected["world"]);
}

/// The game stamps a new global entry with its clock; we leave `last_used` out.
#[test]
fn a_global_entry_our_tools_add_has_no_last_used() {
    let case = "world_no_timestamp";
    let (mut resource, _) = global_values(case, &SavedSettings::default());
    assert_eq!(resource.last_used(), 0);
    resource
        .set("banana:slider", SettingValue::Float(8.0))
        .unwrap();
    let document = SavedSettings::save(SettingsFile::Global, &FileState::Missing, [&resource])
        .unwrap()
        .unwrap();
    assert_eq!(document.settings[0].last_used, None);
}

#[test]
fn the_saved_file_s_version_follows_its_values() {
    let case = "writer_version";
    let expected = expected(case);
    let expected = expected.as_object().unwrap();
    let (mut settings, _) = global_values(case, &SavedSettings::default());
    settings
        .set("banana:slider", SettingValue::Float(5.0))
        .unwrap();
    let plain = SavedSettings::save(SettingsFile::Global, &FileState::Missing, [&settings])
        .unwrap()
        .unwrap();
    assert_eq!(
        Value::from(plain.format_version().to_string()),
        expected["plain"]
    );
    settings
        .set(
            "banana:fruits",
            SettingValue::StringList(vec!["apple".to_owned()]),
        )
        .unwrap();
    let list = SavedSettings::save(SettingsFile::Global, &FileState::Missing, [&settings])
        .unwrap()
        .unwrap();
    assert_eq!(
        Value::from(list.format_version().to_string()),
        expected["list"]
    );
}

/// `count` global entries for packs other than [`PACK`], the newest last.
fn many(count: u128) -> SavedSettings {
    SavedSettings {
        settings: (0..count)
            .map(|i| {
                let mut entry = Settings::new(Uuid::from_u128(1000 + i), IndexMap::new());
                entry
                    .values
                    .insert("banana:slider".to_owned(), SettingValue::Float(2.0));
                entry.last_used = u64::try_from(i).ok();
                entry
            })
            .collect(),
    }
}

#[test]
fn the_world_save_is_never_pruned() {
    let pack = changed_pack(PACK);
    let world = SavedSettings::save(SettingsFile::World, &FileState::Read(many(200)), [&pack])
        .unwrap()
        .unwrap();
    assert_eq!(world.settings.len(), 201);
}

/// 127 entries and the new one are exactly the limit: nothing is cut and nothing reordered.
#[test]
fn a_global_save_at_128_entries_is_not_pruned() {
    let pack = changed_pack(PACK);
    let at_limit = SavedSettings::save(SettingsFile::Global, &FileState::Read(many(127)), [&pack])
        .unwrap()
        .unwrap();
    assert_eq!(at_limit.settings.len(), 128);
    assert_eq!(at_limit.settings[0].pack_id, Uuid::from_u128(1000));
    assert_eq!(at_limit.settings[127].pack_id, PACK);
}

/// One more: the newest 128 stay, newest first, and the entry without `last_used` goes.
#[test]
fn a_global_save_above_128_entries_keeps_the_newest_128_newest_first() {
    let pack = changed_pack(PACK);
    let over = SavedSettings::save(SettingsFile::Global, &FileState::Read(many(128)), [&pack])
        .unwrap()
        .unwrap();
    assert_eq!(over.settings.len(), 128);
    assert_eq!(bedrock_addon::pack::settings::MAX_GLOBAL_ENTRIES, 128);
    assert_eq!(over.settings[0].pack_id, Uuid::from_u128(1127));
    assert!(over.get(PACK).is_none());
}

#[test]
fn prune_to_one_fewer_drops_the_oldest_and_orders_newest_first() {
    let stamped = |id: u128, used: Option<u64>| {
        let mut entry = Settings::new(Uuid::from_u128(id), IndexMap::new());
        entry.last_used = used;
        entry
    };
    let mut document = SavedSettings {
        settings: vec![stamped(1, Some(0)), stamped(2, None), stamped(3, Some(9))],
    };
    document.prune(3);
    assert_eq!(
        document.settings[0].pack_id,
        Uuid::from_u128(1),
        "at the limit nothing moves"
    );
    document.prune(2);
    assert_eq!(
        document
            .settings
            .iter()
            .map(|e| e.pack_id)
            .collect::<Vec<_>>(),
        [Uuid::from_u128(3), Uuid::from_u128(1)],
        "a `last_used` of 0 still outranks none"
    );
    document.prune(0);
    assert!(document.settings.is_empty());
}

#[test]
fn a_prune_keeps_the_most_recently_used() {
    let case = "prune";
    let mut document = saved(case);
    document.prune(4);
    assert_eq!(ids(&document), expected_ids(case));
    // At or under the limit nothing moves.
    let mut document = saved(case);
    document.prune(8);
    assert_eq!(ids(&document), ids(&saved(case)));
}

#[test]
fn a_prune_drops_the_entries_without_last_used_first() {
    let case = "prune_missing_last_used";
    let mut document = saved(case);
    document.prune(2);
    assert_eq!(ids(&document), expected_ids(case));
}

#[test]
fn a_prune_keeps_tied_entries_in_file_order() {
    let tied = |id: u128| {
        let mut entry = Settings::new(Uuid::from_u128(id), IndexMap::new());
        entry.last_used = Some(7);
        entry
    };
    let mut document = SavedSettings {
        settings: vec![tied(3), tied(1), tied(2)],
    };
    document.prune(2);
    assert_eq!(
        document
            .settings
            .iter()
            .map(|e| e.pack_id)
            .collect::<Vec<_>>(),
        [Uuid::from_u128(3), Uuid::from_u128(1)]
    );
}

/// 150 entries whose `last_used` repeats 0, 1, 2: far more ties than a sort handles by
/// insertion, and the pack ids the newest 128 of them are: every 2, every 1, then the first 28
/// of the 0s, each group in file order.
fn a_large_file_of_ties() -> (SavedSettings, Vec<Uuid>) {
    let mut previous = SavedSettings::default();
    for i in 0..150_u64 {
        let mut values = IndexMap::new();
        values.insert("banana:slider".to_owned(), SettingValue::Float(2.0));
        let mut entry = Settings::new(Uuid::from_u128(u128::from(i) + 1), values);
        entry.last_used = Some(i % 3);
        previous.settings.push(entry);
    }
    let mut expected = Vec::new();
    for used in [2, 1, 0] {
        expected.extend(
            previous
                .settings
                .iter()
                .filter(|entry| entry.last_used == Some(used))
                .map(|entry| entry.pack_id),
        );
    }
    expected.truncate(128);
    (previous, expected)
}

#[test]
fn a_prune_of_a_large_file_keeps_tied_entries_in_file_order() {
    let (previous, expected) = a_large_file_of_ties();
    let mut pruned = previous;
    pruned.prune(128);
    assert_eq!(
        pruned
            .settings
            .iter()
            .map(|e| e.pack_id)
            .collect::<Vec<_>>(),
        expected
    );
}

/// The same through a global save (the pack given has nothing to store).
#[test]
fn a_global_save_of_a_large_file_keeps_tied_entries_in_file_order() {
    let (previous, expected) = a_large_file_of_ties();
    let (unchanged, _) = global_values("defaults_only", &SavedSettings::default());
    let saved = SavedSettings::save(
        SettingsFile::Global,
        &FileState::Read(previous),
        [&unchanged],
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        saved.settings.iter().map(|e| e.pack_id).collect::<Vec<_>>(),
        expected
    );
}

#[test]
fn a_save_over_a_failed_file_is_refused_for_either_file() {
    let pack = changed_pack(PACK);
    for file in [SettingsFile::World, SettingsFile::Global] {
        assert_eq!(
            SavedSettings::save(file, &FileState::Failed, [&pack]),
            Err(SaveRefused::FileFailedToLoad),
            "{file:?}"
        );
    }
}

#[test]
fn a_missing_file_is_written_for_either_file() {
    let pack = changed_pack(PACK);
    for file in [SettingsFile::World, SettingsFile::Global] {
        assert!(
            SavedSettings::save(file, &FileState::Missing, [&pack])
                .unwrap()
                .is_some()
        );
    }
}

#[test]
fn a_save_of_no_pack_over_a_failed_file_writes_nothing() {
    for file in [SettingsFile::World, SettingsFile::Global] {
        assert_eq!(SavedSettings::save(file, &FileState::Failed, []), Ok(None));
    }
}

/// The game overwrites a file that failed to load with the changed values alone; we refuse the
/// save, so the file keeps what it held.
#[test]
fn a_file_that_failed_to_load_is_not_overwritten() {
    let case = "failed_file_not_overwritten";
    let bytes = fixture(&format!("runtime/{case}/saved.json"));
    assert!(
        SavedSettings::parse(&bytes).is_err(),
        "the file fails to load"
    );
    let mut settings = world_values(&manifest(case), &SavedSettings::default());
    settings
        .set("banana:slider", SettingValue::Float(6.0))
        .unwrap();
    assert_eq!(
        SavedSettings::save(SettingsFile::World, &FileState::Failed, [&settings]),
        Err(SaveRefused::FileFailedToLoad)
    );
}

/// What vanilla writes over a file that failed to load (the save of a file it takes for
/// missing): the changed value alone, without anything the failed file held.
#[test]
fn what_vanilla_writes_over_a_failed_file_holds_only_the_changed_value() {
    let case = "failed_file_not_overwritten";
    let bytes = fixture(&format!("runtime/{case}/saved.json"));
    let mut settings = world_values(&manifest(case), &SavedSettings::default());
    settings
        .set("banana:slider", SettingValue::Float(6.0))
        .unwrap();
    let overwrite = SavedSettings::save(SettingsFile::World, &FileState::Missing, [&settings])
        .unwrap()
        .expect("a missing file is written");
    assert_eq!(overwrite.settings.len(), 1);
    assert_eq!(
        overwrite.settings[0].values.keys().collect::<Vec<_>>(),
        ["banana:slider"]
    );
    let held = String::from_utf8(bytes).unwrap();
    assert!(held.contains("\"comment\""), "the failed file holds more");
    assert!(!overwrite.to_json().unwrap().contains("comment"));
}

#[test]
fn a_failed_file_without_changes_writes_nothing() {
    let case = "failed_file_no_changes";
    assert!(SavedSettings::parse(&fixture(&format!("runtime/{case}/saved.json"))).is_err());
    let settings = world_values(&manifest(case), &SavedSettings::default());
    assert_eq!(
        SavedSettings::save(SettingsFile::World, &FileState::Failed, [&settings]),
        Ok(None)
    );
}
