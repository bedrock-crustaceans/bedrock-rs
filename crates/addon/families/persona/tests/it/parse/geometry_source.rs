//! The members of a geometry source read into the typed value: arm and body sizes, the side
//! and zone that make a side piece, and the face flag.

use bedrock_addon_family_persona::{ArmSize, BodySize, FaceFlag, GeometrySource, Written};

use crate::common::{found, hat, meta, value};

/// The geometry file every piece of these tests brings: one empty model `g`.
const MODEL: (&str, &str) = ("hat.geometry.json", r#"{ "g": {} }"#);

#[test]
fn the_arm_size_of_a_geometry_source_reads_as_its_enum_or_none() {
    let pieces = hat(
        &meta(
            r#""geometry_sources": [{ "geometry": "g", "arm_size": "" }, { "geometry": "g", "arm_size": "slim" }, { "geometry": "g", "arm_size": "wide" }, { "geometry": "g" }]"#,
        ),
        &[MODEL],
    );
    assert_eq!(found(&pieces), Vec::<String>::new());
    let sources = value(&pieces).geometry_sources.as_ref().unwrap();
    let read: Vec<Option<ArmSize>> = sources.iter().map(GeometrySource::arm_size).collect();
    assert_eq!(read, [None, Some(ArmSize::Slim), Some(ArmSize::Wide), None]);
    assert_eq!(
        sources[0].arm_size,
        Some(Written::Known(ArmSize::Unspecified))
    );
    assert_eq!(sources[3].arm_size, None);
}

#[test]
fn the_body_size_of_a_geometry_source_is_the_same_enum_as_the_body_variant() {
    let pieces = hat(
        &meta(
            r#""geometry_sources": [{ "geometry": "g" }, { "geometry": "g", "body_size": "" }, { "geometry": "g", "body_size": "tall" }]"#,
        ),
        &[MODEL],
    );
    // The empty text is the constant the game takes for medium.
    assert_eq!(found(&pieces), Vec::<String>::new());
    let sources = value(&pieces).geometry_sources.as_ref().unwrap();
    let read: Vec<Option<BodySize>> = sources.iter().map(GeometrySource::body_size).collect();
    assert_eq!(read, [None, Some(BodySize::Medium), Some(BodySize::Tall)]);
}

#[test]
fn a_geometry_source_with_a_side_and_a_zone_makes_a_side_piece() {
    let both = hat(
        r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_arms", "geometry_sources": [{ "geometry": "g" }, { "geometry": "g", "side": "left", "zone": "left_arm" }] }"#,
        &[MODEL],
    );
    assert!(value(&both).can_be_side_piece());
}

#[test]
fn a_zone_text_counts_as_a_zone_whatever_it_holds() {
    // "Empty" is the reader's: a missing member and an empty list. A string is never empty to
    // it, whatever it holds.
    for members in [
        r#""side": "left", "zone": """#,
        r#""side": "right", "zone": "left_arm""#,
        r#""side": "both", "zone": ["a"]"#,
    ] {
        let pieces = hat(
            &format!(
                r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_arms", "geometry_sources": [{{ "geometry": "g", {members} }}] }}"#
            ),
            &[MODEL],
        );
        assert!(value(&pieces).can_be_side_piece(), "{members}");
    }
}

#[test]
fn a_side_or_a_zone_alone_makes_no_side_piece() {
    for members in [
        r#""side": "left""#,
        r#""zone": "left_arm""#,
        r#""side": "left", "zone": []"#,
    ] {
        let pieces = hat(
            &format!(
                r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_arms", "geometry_sources": [{{ "geometry": "g", {members} }}] }}"#
            ),
            &[MODEL],
        );
        assert!(!value(&pieces).can_be_side_piece(), "{members}");
    }
}

#[test]
fn is_face_is_a_text_that_reads_as_a_flag() {
    // 1.26.40 types it an optional string: vanilla's `"true"` is the type, a boolean is not.
    let pieces = hat(
        &meta(
            r#""geometry_sources": [{ "geometry": "g", "is_face": "true" }, { "geometry": "g", "is_face": "false" }, { "geometry": "g" }, { "geometry": "g", "is_face": "yes" }]"#,
        ),
        &[MODEL],
    );
    assert_eq!(found(&pieces), Vec::<String>::new());
    let sources = value(&pieces).geometry_sources.as_ref().unwrap();
    let read: Vec<Option<bool>> = sources.iter().map(GeometrySource::is_face).collect();
    assert_eq!(read, [Some(true), Some(false), None, Some(false)]);
    assert_eq!(sources[0].is_face, Some(FaceFlag::Text("true".to_owned())));
}

#[test]
fn a_face_flag_built_by_hand_may_be_a_boolean() {
    assert!(FaceFlag::Bool(true).value());
}
