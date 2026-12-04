//! The marker components, whose whole value is the empty object.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    EntityComponent, IsBaby, UsesLegacyAmbientSounds,
};

use crate::common::component::*;

/// The 49 `minecraft:` marker keys: components whose whole value is the empty object.
const MARKERS: [&str; 49] = [
    "body_rotation_always_follows_head",
    "body_rotation_blocked",
    "can_climb",
    "can_fly",
    "can_power_jump",
    "fire_immune",
    "input_ground_controlled",
    "is_baby",
    "is_charged",
    "is_chested",
    "is_hidden_when_invisible",
    "is_ignited",
    "is_illager_captain",
    "is_pregnant",
    "is_saddled",
    "is_shaking",
    "is_sheared",
    "is_stackable",
    "is_stunned",
    "is_tamed",
    "renders_when_invisible",
    "rotation_axis_aligned",
    "rotation_locked_to_vehicle",
    "block_climber",
    "can_join_raid",
    "dimension_bound",
    "item_hopper",
    "out_of_control",
    "suspect_tracking",
    "transient",
    "uses_legacy_friction",
    "uses_uniform_air_drag",
    "vibration_damper",
    "vibration_listener",
    "annotation.open_door",
    "bucketable",
    "cannot_be_attacked",
    "floats_in_liquid",
    "hide",
    "managed_wandering_trader",
    "not_pickable_from_inside",
    "persistent",
    "trade_resupply",
    "trust",
    "wants_jockey",
    "can_stand_on_powder_snow",
    "freezing_immune",
    "freezing_vulnerable",
    "uses_legacy_ambient_sounds",
];

#[test]
fn every_marker_reads_an_empty_object_as_a_typed_value() {
    for key in MARKERS {
        let key = format!("minecraft:{key}");
        let (value, d) = read(&key, "{}", ConvertMode::Strict);
        assert!(d.is_empty(), "{key}: {d:?}");
        let value = value.unwrap_or_else(|| panic!("{key} dropped"));
        assert!(
            !matches!(value, EntityComponent::Dynamic(_)),
            "{key} is typed"
        );
    }
}

#[test]
fn a_marker_that_is_not_an_object_is_refused_by_a_strict_read() {
    let (value, d) = read_as::<IsBaby>("true", ConvertMode::Strict);
    assert!(value.is_none());
    assert!(
        has(&d, |c| c.id() == "core/invalid_type", Severity::Error, ""),
        "{d:?}"
    );
}

#[test]
fn a_marker_that_is_not_an_object_is_dropped_with_an_information_in_the_lenient_conversion() {
    // A value that is not an object gets `InvalidValue`, an information of the crate's own,
    // and the component is dropped.
    let (value, d) = read_as::<UsesLegacyAmbientSounds>("[]", ConvertMode::Lenient);
    assert!(value.is_none(), "dropped");
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(has(
        &d,
        |c| c.id() == "core/invalid_value",
        Severity::Info,
        ""
    ));
}
