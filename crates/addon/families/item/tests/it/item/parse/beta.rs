//! Reading a beta item: its sound members, its defaults and its `components`.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::Beta;
use bedrock_addon_family_item::component::{
    AllowOffHand, DurabilitySensor, DurabilityThreshold, Record, SwingSounds, UseModifiers,
};

use crate::item::common::*;

/// The sound members of a beta item take an enum name (`record.cat`) and a
/// `sound_definitions.json` name (`demo.custom`); both are kept as written (the `LevelSoundEvent`
/// names are not accepted here).
#[test]
fn beta_sound_members_take_event_and_definition_names() {
    for sound in ["record.cat", "demo.custom"] {
        let document = Beta::parse(
            &PackPath::from_static("items/x.json"),
            sounds("beta", sound).as_bytes(),
            &beta_apis(),
        )
        .unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
        let c = &document.components;
        assert_eq!(
            c.get::<UseModifiers>()
                .unwrap()
                .start_sound
                .as_ref()
                .unwrap()
                .as_str(),
            sound
        );
        let swing = c.get::<SwingSounds>().unwrap();
        for name in [
            &swing.attack_miss,
            &swing.attack_hit,
            &swing.attack_critical_hit,
        ] {
            assert_eq!(name.as_ref().unwrap().as_str(), sound);
        }
        assert_eq!(
            c.get::<Record>()
                .unwrap()
                .sound_event
                .as_ref()
                .unwrap()
                .as_str(),
            sound
        );
        let sensor = c.get::<DurabilitySensor>().unwrap();
        assert_eq!(
            sensor.durability_thresholds[0]
                .sound_event
                .as_ref()
                .unwrap()
                .as_str(),
            sound
        );
        // allow_off_hand is the 1.20.50 type
        assert!(c.get::<AllowOffHand>().unwrap().value);
    }
}

/// The beta `allow_off_hand` defaults to `value: true`
/// (`TypeSchema<Beta::AllowOffHandItemComponent>::doLoad`); the stable one to false. A bare
/// value or a written `value` is read as written in both.
#[test]
fn a_beta_allow_off_hand_defaults_to_true() {
    let document = |version: &str, value: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:allow_off_hand": {value}, "minecraft:max_stack_size": 1}}}}}}"#
        )
    };
    let beta = |value: &str| {
        Beta::parse(
            &PackPath::from_static("items/x.json"),
            document("beta", value).as_bytes(),
            &beta_apis(),
        )
        .unwrap_or_else(|r| panic!("{:#?}", r.diagnostics))
        .components
        .get::<AllowOffHand>()
        .unwrap()
        .value
    };
    let stable = |value: &str| {
        loads(&document("1.26.50", value), &third_party())
            .components
            .get::<AllowOffHand>()
            .unwrap()
            .value
    };
    assert!(beta("{}"));
    assert!(!stable("{}"));
    for (value, expected) in [
        ("true", true),
        ("false", false),
        (r#"{"value": false}"#, false),
        (r#"{"value": true}"#, true),
    ] {
        assert_eq!(beta(value), expected, "{value}");
        assert_eq!(stable(value), expected, "{value}");
    }
}

/// The values the game gives a `record` or a durability threshold member the document leaves
/// out; the crate keeps the member unset (the writer leaves it out again) and states the value.
#[test]
fn the_defaults_of_record_and_of_a_durability_threshold() {
    let record = Record::default();
    assert_eq!(record.effective_comparator_signal(), 1);
    assert_eq!(record.effective_duration(), 0.0);
    assert_eq!(record.effective_beta_sound_event(), "");
    assert_eq!(Record::STABLE_DEFAULT_SOUND_EVENT, 615);
    let threshold = DurabilityThreshold::default();
    assert_eq!(threshold.effective_sound_event(), "");
    assert_eq!(DurabilityThreshold::DEFAULT_PARTICLE_TYPE, 0);
}

/// The written members of a `record` are read as written.
#[test]
fn the_written_members_of_a_beta_record_are_its_values() {
    let written = Beta::parse(
        &PackPath::from_static("items/x.json"),
        sounds("beta", "record.cat").as_bytes(),
        &beta_apis(),
    )
    .unwrap();
    let record = written.components.get::<Record>().unwrap();
    assert_eq!(record.effective_duration(), 5.0);
    assert_eq!(record.effective_beta_sound_event(), "record.cat");
}

/// The refusal of the beta item `text`.
#[track_caller]
fn beta_refused(text: &str) -> bedrock_addon_core::diagnostic::Diagnostics {
    match Beta::parse(
        &PackPath::from_static("items/x.json"),
        text.as_bytes(),
        &beta_apis(),
    ) {
        Ok(_) => panic!("loaded"),
        Err(rejected) => rejected.diagnostics,
    }
}

/// A beta document is not routed to the legacy format, so the binding of `components` with
/// `ComponentStorageConstraint::minSize(1)` refuses an empty one.
#[test]
fn a_beta_item_with_empty_components_is_refused() {
    let d = beta_refused(
        r#"{"format_version": "beta", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {}}}"#,
    );
    assert!(
        d.iter().any(
            |f| f.severity == bedrock_addon_core::diagnostic::Severity::Error
                && f.code.to_string() == "too few input components, expected at least 1"
                && f.location.json_path.to_string() == "minecraft:item/components"
        ),
        "{d:#?}"
    );
}

/// `components` is required in a beta document.
#[test]
fn a_beta_item_without_components_is_refused() {
    let d = beta_refused(
        r#"{"format_version": "beta", "minecraft:item": {"description": {"identifier": "demo:x"}}}"#,
    );
    assert!(
        d.iter().any(
            |f| f.severity == bedrock_addon_core::diagnostic::Severity::Error
                && matches!(f.code.id(), "core/missing_required_field")
                && f.location.json_path.to_string() == "minecraft:item/components"
        ),
        "{d:#?}"
    );
}
