//! The step from 1.26.30 to 1.26.50, which turns the `LevelSoundEvent` of the four sound
//! members into its name: the engine's gtest items (`tests/fixtures/item/engine/`) and the
//! vanilla JSON items that run it.

use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_item::Item;
use bedrock_addon_family_item::component::{SwingSounds, UseModifiers};

use super::super::common::*;

/// `UseModifiersItemComponentServerTests::srv_UseModifiersItemWithLegacyStartSound_Load_
/// UpgradesEnumToTheSameSound`: a 1.20.50 item's enum start sound survives the
/// upgrade as the same sound.
#[test]
fn a_legacy_start_sound_upgrades_to_the_same_sound() {
    let document = loads(&gtest("use_modifiers-2"), &third_party());
    assert!(document.version().upgraded);
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert_eq!(modifiers.start_sound.as_ref().unwrap().as_str(), "hurt");
    assert_eq!(written_version(document.value()), "1.26.50");
}

/// `SwingSoundsItemComponentServerTests` -2 (1.21.130, the enum): the sounds upgrade to the
/// same names.
#[test]
fn swing_sounds_upgrade_to_the_same_names() {
    let custom = loads(&gtest("swing_sounds-2"), &third_party());
    let swing = custom.components.get::<SwingSounds>().unwrap();
    let names: Vec<&str> = [
        &swing.attack_miss,
        &swing.attack_hit,
        &swing.attack_critical_hit,
    ]
    .iter()
    .map(|name| name.as_ref().unwrap().as_str())
    .collect();
    assert_eq!(names, ["undefined", "fly", "jump"]);
    assert_eq!(written_version(custom.value()), "1.26.50");
}

/// `SwingSoundsItemComponentServerTests` -1 (1.21.130): the one sound of the default item
/// upgrades to its name, and the others stay absent.
#[test]
fn a_default_swing_sound_upgrades_to_its_name_alone() {
    let default = loads(&gtest("swing_sounds-1"), &third_party());
    let swing = default.components.get::<SwingSounds>().unwrap();
    assert_eq!(swing.attack_miss.as_ref().unwrap().as_str(), "undefined");
    assert!(swing.attack_hit.is_none() && swing.attack_critical_hit.is_none());
}

/// The loaded value without the legacy reading (derived from the JSON each side holds).
fn value_of(item: &Item) -> Item {
    let mut item = item.clone();
    item.legacy.shared.clear();
    item
}

/// `vanilla_1.20.50/items/apple.json`, the one 1.26.30 JSON item, in the base game's pack.
fn vanilla_apple() -> (String, bedrock_addon_core::load::LoadContext) {
    let mut base = third_party();
    base.is_base_game_pack = true;
    (item_fixture("vanilla/apple_1_26_30.json"), base)
}

#[test]
fn the_vanilla_1_26_30_apple_loads_as_1_26_30_without_a_finding() {
    let (text, base) = vanilla_apple();
    let document = loads(&text, &base);
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 30));
}

/// The apple runs the step as an identity: the item written at 1.26.50 reads back as the same
/// item, with no finding.
#[test]
fn the_vanilla_1_26_30_apple_runs_the_step_unchanged() {
    let (text, base) = vanilla_apple();
    let document = loads(&text, &base);
    let written = document.to_json().unwrap();
    let again = loads(&written, &base);
    assert!(
        above_info(again.diagnostics()).is_empty(),
        "{:#?}",
        again.diagnostics()
    );
    assert!(!again.version().upgraded);
    assert_eq!(
        value_of(again.value()),
        value_of(document.value()),
        "{written}"
    );
    assert_eq!(written_version(document.value()), "1.26.50");
}

/// The vanilla spears (1.21.100) name their sounds by level sound event; the step
/// carries the names into 1.26.50.
#[test]
fn the_vanilla_spear_carries_its_sound_names_into_1_26_50() {
    let mut base = third_party();
    base.is_base_game_pack = true;
    let document = loads(&item_fixture("vanilla/diamond_spear_1_21_100.json"), &base);
    // (a 1.21.60–1.21.109 item's absent category is told at `description`)
    assert!(
        document.diagnostics().iter().all(|f| !f
            .location
            .json_path
            .to_string()
            .contains("components")),
        "{:#?}",
        document.diagnostics()
    );
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert_eq!(
        modifiers.start_sound.as_ref().unwrap().as_str(),
        "item.diamond_spear.use"
    );
    let swing = document.components.get::<SwingSounds>().unwrap();
    assert_eq!(
        swing.attack_hit.as_ref().unwrap().as_str(),
        "item.diamond_spear.attack_hit"
    );
    assert_eq!(written_version(document.value()), "1.26.50");
}
