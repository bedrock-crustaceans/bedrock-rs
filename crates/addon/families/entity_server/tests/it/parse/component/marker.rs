//! The marker components, whose whole value is the empty object.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    EntityComponent, IsBaby, UsesLegacyAmbientSounds,
};

use crate::common::component::*;

/// Markers of each kind the family has: the first, one typed in a later slice and the one only
/// the beta slice binds.
const MARKERS: [&str; 3] = [
    "body_rotation_always_follows_head",
    "can_stand_on_brittle_ice",
    "entity_rotation_always_follows_head",
];

#[test]
fn a_marker_reads_an_empty_object_as_a_typed_value() {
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
