//! The `on_*` trigger components and `on_equipment_changed`.

use bedrock_addon_core::shared::FilterSubject;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    EquipmentSlot, OnDeath, OnEquipmentChanged, OnFriendlyAnger, OnHurt, OnHurtByPlayer, OnIgnite,
    OnStartLanding, OnStartTakeoff, OnTargetAcquired, OnTargetEscape, OnWakeWithOwner,
};

use bedrock_addon_core::diagnostic::Severity;

use crate::common::component::*;

const TRIGGERS: [&str; 10] = [
    "on_death",
    "on_friendly_anger",
    "on_hurt",
    "on_hurt_by_player",
    "on_ignite",
    "on_start_landing",
    "on_start_takeoff",
    "on_target_acquired",
    "on_target_escape",
    "on_wake_with_owner",
];

#[test]
fn every_trigger_component_reads_event_target_and_filters() {
    let text = r#"{"event": "minecraft:become_aggressive", "target": "self",
                   "filters": {"test": "is_family", "subject": "other", "value": "player"}}"#;
    for key in TRIGGERS {
        let key = format!("minecraft:{key}");
        let (value, d) = read(&key, text, ConvertMode::Strict);
        assert!(d.is_empty(), "{key}: {d:?}");
        assert!(value.is_some(), "{key}");
    }
}

#[test]
fn on_target_acquired_reads_its_event_and_target() {
    let value = round_trip::<OnTargetAcquired>(
        r#"{"event": "minecraft:become_aggressive", "target": "self"}"#,
    );
    assert_eq!(value.event, "minecraft:become_aggressive");
    assert_eq!(value.target, FilterSubject::Self_);
    assert!(value.filters.is_none());
}

#[test]
fn on_death_defaults_to_no_event_on_self() {
    let (death, _) = strict::<OnDeath>("{}");
    assert_eq!(death, OnDeath::default());
    assert_eq!(death.event, "");
    assert_eq!(death.target, FilterSubject::Self_);
}

#[test]
fn on_hurt_reads_another_target() {
    let (hurt, _) = strict::<OnHurt>(r#"{"event": "x:hurt", "target": "other"}"#);
    assert_eq!(hurt.target, FilterSubject::Other);
}

/// The trigger components other than `on_death` read `{}` as their default, with no finding.
#[test]
fn every_other_trigger_component_reads_an_empty_object_as_its_default() {
    fn empty_is_default<T>()
    where
        T: bedrock_addon_core::document::Component<
                Set = bedrock_addon_family_entity_server::component::EntityComponent,
            > + Default
            + PartialEq
            + std::fmt::Debug,
    {
        let (value, d) = strict::<T>("{}");
        assert!(d.is_empty(), "{d:?}");
        assert_eq!(value, T::default());
    }
    empty_is_default::<OnFriendlyAnger>();
    empty_is_default::<OnHurtByPlayer>();
    empty_is_default::<OnIgnite>();
    empty_is_default::<OnStartLanding>();
    empty_is_default::<OnStartTakeoff>();
    empty_is_default::<OnTargetEscape>();
    empty_is_default::<OnWakeWithOwner>();
}

#[test]
fn a_trigger_with_an_unknown_target_is_refused_by_a_strict_read() {
    let (value, d) = read_as::<OnHurt>(
        r#"{"event": "x:e", "target": "nobody"}"#,
        ConvertMode::Strict,
    );
    assert!(value.is_none());
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_type",
            Severity::Error,
            "target"
        ),
        "{d:?}"
    );
}

#[test]
fn on_equipment_changed_reads_its_slots() {
    let value = round_trip::<OnEquipmentChanged>(
        r#"{"slots": [{"slot": "slot.armor.head", "on_equip": "x:helmet_on", "on_unequip": "x:helmet_off"},
                      {"on_equip": "x:held"}]}"#,
    );
    assert_eq!(value.slots.len(), 2);
    assert_eq!(value.slots[0].slot, EquipmentSlot::ArmorHead);
    assert_eq!(value.slots[1].slot, EquipmentSlot::WeaponMainhand);
    assert_eq!(value.slots[1].on_unequip, "");
}
