//! The four sound members and `record.sound_event`: which names each format takes, and how a
//! host's provider checks and spells them.

use bedrock_addon_family_item::component::{SwingSounds, UseModifiers};

use super::super::common::*;

/// `srv_UseModifiersItemWithCustomStartSoundName_Load_StartSoundIsTheCustomSoundName`: at
/// 1.26.50 a name that is no level sound event is kept as written.
#[test]
fn a_1_26_50_start_sound_takes_any_sound_name() {
    let document = loads(&gtest("use_modifiers-1"), &third_party());
    assert!(!document.version().upgraded);
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert_eq!(
        modifiers.start_sound.as_ref().unwrap().as_str(),
        "test_pack:custom_start"
    );
}

/// `SwingSoundsItemComponentServerTests` -3 (1.26.50, a sound name): the name is kept.
#[test]
fn a_1_26_50_swing_sound_takes_any_sound_name() {
    let string = loads(&gtest("swing_sounds-3"), &third_party());
    let swing = string.components.get::<SwingSounds>().unwrap();
    assert_eq!(
        swing.attack_hit.as_ref().unwrap().as_str(),
        "test_pack:custom_swing"
    );
}

/// A document of `version` whose `members` (one component each) name `sound`.
fn sounding(version: &str, component: &str) -> String {
    item(version, "demo:x", component)
}

/// The components that name `sound` in each of the four sound members, one per entry with
/// the member's path below `components`.
fn sound_members(sound: &str) -> Vec<(String, &'static str)> {
    vec![
        (
            format!(
                r#""minecraft:use_modifiers": {{"use_duration": 1.0, "start_sound": "{sound}"}}"#
            ),
            "minecraft:use_modifiers/start_sound",
        ),
        (
            format!(r#""minecraft:swing_sounds": {{"attack_hit": "{sound}"}}"#),
            "minecraft:swing_sounds/attack_hit",
        ),
        (
            format!(
                r#""minecraft:durability": {{"max_durability": 10}}, "minecraft:durability_sensor": {{"durability_thresholds": [{{"durability": 5, "sound_event": "{sound}"}}]}}"#
            ),
            "minecraft:durability_sensor/durability_thresholds/0/sound_event",
        ),
    ]
}

/// Whether `d` has an `InvalidEnumValue` error at `minecraft:item/components/<path>`.
fn enum_error_at(d: &bedrock_addon_core::diagnostic::Diagnostics, path: &str) -> bool {
    d.iter().any(|f| {
        f.severity == bedrock_addon_core::diagnostic::Severity::Error
            && f.code.id() == "core/invalid_enum_value"
            && f.location.json_path.to_string() == format!("minecraft:item/components/{path}")
    })
}

/// Below 1.26.50 the four sound members bind `LevelSoundEvent`
/// (`bindLevelSoundEventType` in `v1_26_30::UseModifiersItemComponent`,
/// `v1_21_10::DurabilityThreshold`, `v1_21_90::SwingSounds`): a name that is
/// no level sound event is an enum error that rejects the item.
#[test]
fn below_1_26_50_a_sound_member_takes_only_level_sound_event_names() {
    for version in ["1.21.90", "1.26.0", "1.26.30", "1.26.40"] {
        for (component, path) in sound_members("demo.custom") {
            let d = rejects(&sounding(version, &component), &third_party());
            assert!(enum_error_at(&d, path), "{version} {path}: {d:#?}");
        }
        for (component, _) in sound_members("hurt") {
            loads(&sounding(version, &component), &third_party());
        }
    }
}

#[test]
fn from_1_26_50_a_sound_member_takes_any_name() {
    for (component, _) in sound_members("demo.custom") {
        loads(&sounding("1.26.50", &component), &third_party());
    }
}

/// The gtest fixture -1 with its placeholder left in names no level sound event.
#[test]
fn a_swing_sound_placeholder_is_no_level_sound_event() {
    let d = rejects(&item_fixture("engine/swing_sounds-1.json"), &third_party());
    assert!(
        enum_error_at(&d, "minecraft:swing_sounds/attack_miss"),
        "{d:#?}"
    );
}

/// The stable `record.sound_event` is a `LevelSoundEvent` at every stable
/// version, 1.26.50 included (`v1_20_50::RecordItemComponent`); only the beta struct
/// re-binds it as a sound name. The enum error is the one finding of the refusal.
#[test]
fn a_stable_record_takes_only_level_sound_event_names() {
    let record = |sound: &str| {
        format!(r#""minecraft:record": {{"sound_event": "{sound}", "duration": 5.0}}"#)
    };
    for version in ["1.20.50", "1.26.30", "1.26.50"] {
        let d = rejects(&sounding(version, &record("demo.custom")), &third_party());
        let told: Vec<_> = d
            .iter()
            .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
            .collect();
        assert_eq!(
            told,
            [(
                "core/invalid_enum_value",
                bedrock_addon_core::diagnostic::Severity::Error,
                "minecraft:item/components/minecraft:record/sound_event".to_owned()
            )],
            "{version}"
        );
        loads(&sounding(version, &record("record.cat")), &third_party());
    }
}

/// A host whose provider has one level sound event, `custom.boom`, compared without case.
struct OneSound;

impl bedrock_addon_core::load::BuiltIns for OneSound {
    fn contains(&self, _kind: &'static str, _id: &str) -> bool {
        false
    }
    fn level_sound_event(&self, name: &str) -> Option<&str> {
        name.eq_ignore_ascii_case("custom.boom")
            .then_some("custom.boom")
    }
}

/// A 1.26.30 item whose start sound is the host's event, spelled in another case.
const HOSTED_START_SOUND: &str =
    r#""minecraft:use_modifiers": {"use_duration": 1.0, "start_sound": "Custom.Boom"}"#;
/// A 1.26.30 item whose start sound is a game's event, spelled in another case.
const VANILLA_START_SOUND: &str =
    r#""minecraft:use_modifiers": {"use_duration": 1.0, "start_sound": "Hurt"}"#;

/// Without a host's provider the 1.26.30 start sound is checked against the game's table: a
/// name outside it is an enum error, a name in it is spelled as the table spells it.
#[test]
fn a_legacy_start_sound_is_checked_and_spelled_by_the_game_s_table() {
    let tables = third_party();
    let custom = item("1.26.30", "demo:x", HOSTED_START_SOUND);
    let d = rejects(&custom, &tables);
    assert!(
        enum_error_at(&d, "minecraft:use_modifiers/start_sound"),
        "{d:#?}"
    );
    let document = loads(&item("1.26.30", "demo:x", VANILLA_START_SOUND), &tables);
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert_eq!(modifiers.start_sound.as_ref().unwrap().as_str(), "hurt");
}

/// The context's provider checks and spells the 1.26.30 start sound: the host's event is
/// accepted and rewritten to its spelling, and the rewrite is told.
#[test]
fn a_legacy_start_sound_of_the_host_is_accepted_and_spelled_by_its_provider() {
    let mut hosted = third_party();
    hosted.set_built_ins(Some(std::sync::Arc::new(OneSound)));
    let document = loads(&item("1.26.30", "demo:x", HOSTED_START_SOUND), &hosted);
    let modifiers = document.components.get::<UseModifiers>().unwrap();
    assert_eq!(
        modifiers.start_sound.as_ref().unwrap().as_str(),
        "custom.boom"
    );
    assert_eq!(
        with_code(document.diagnostics(), "core/value_rewritten").len(),
        1
    );
}

/// A name the host's provider does not know is the enum error a name outside the game's
/// table is, even a game's own event.
#[test]
fn a_legacy_start_sound_the_provider_does_not_know_is_refused() {
    let mut hosted = third_party();
    hosted.set_built_ins(Some(std::sync::Arc::new(OneSound)));
    let vanilla = item("1.26.30", "demo:x", VANILLA_START_SOUND);
    let d = rejects(&vanilla, &hosted);
    assert!(
        enum_error_at(&d, "minecraft:use_modifiers/start_sound"),
        "{d:#?}"
    );
}
