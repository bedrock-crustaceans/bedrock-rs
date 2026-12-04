//! What every feature type shares: the loader's refusals of the file, the payload key, the
//! description, unknown members, wrong types and `null`.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity, codes as core_codes};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_feature::{Feature, codes};

use crate::common::{ENFORCE, base_game, cx, doc, error_at, has_text, loads, rejects};

/// Loads `bytes` as the feature file `features/x.json`; its findings when rejected.
fn reject_bytes(bytes: &[u8]) -> Diagnostics {
    match Feature::parse(&PackPath::from_static("features/x.json"), bytes, &cx()) {
        Ok(document) => panic!("loaded: {:?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

#[test]
fn a_text_that_is_no_json_is_refused_naming_the_file() {
    let d = reject_bytes(b"{ not json");
    assert!(d.iter().next().unwrap().is(&codes::INVALID_JSON));
    assert!(has_text(
        &d,
        "[Feature Registry] Passed in contents could not be evaluated as valid JSON in the following file: features/x.json"
    ));
}

#[test]
fn a_description_without_an_identifier_is_refused_naming_the_file() {
    let d = reject_bytes(
        br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {}, "count": 1}}"#,
    );
    error_at(&d, "feature/missing_identifier", "");
    assert!(has_text(
        &d,
        "[Feature Registry] Missing description identifier for JSON in the following file: features/x.json"
    ));
}

#[test]
fn an_empty_identifier_is_refused_naming_the_file() {
    let d = reject_bytes(
        br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": ""}, "count": 1}}"#,
    );
    error_at(&d, "feature/empty_identifier", "");
    assert!(has_text(
        &d,
        "[Feature Registry] Empty description identifier for JSON in the following file: features/x.json"
    ));
}

#[test]
fn an_identifier_without_a_namespace_is_refused() {
    let d = reject_bytes(
        br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "foo"}, "count": 1}}"#,
    );
    error_at(&d, "feature/not_namespaced", "");
    assert!(has_text(
        &d,
        "The feature identifier 'foo' should be in the format namespace:id"
    ));
}

/// The identifier is read from the copy of the payload that stands: a payload written twice
/// with the identifier only in its first copy has no identifier.
#[test]
fn a_doubled_payload_is_identified_by_its_last_copy() {
    let text = r#"{"format_version": "1.13.0", "minecraft:single_block_feature": {"description": {"identifier": "demo:first"}, "places_block": "minecraft:stone"}, "minecraft:single_block_feature": {"description": {}, "places_block": "minecraft:stone"}}"#;
    let d = rejects(text, &cx());
    assert!(
        has_text(
            &d,
            "[Feature Registry] Missing description identifier for JSON in the following file: features/test.json"
        ),
        "{d:#?}"
    );
}

#[test]
fn an_unregistered_payload_key_is_an_unknown_feature_type() {
    let d = rejects(&doc("1.13.0", "nope_feature", ""), &cx());
    let finding = d.iter().find(|f| f.severity == Severity::Error).unwrap();
    assert!(
        finding
            .code
            .args_of(&core_codes::UNKNOWN_PAYLOAD_KEY)
            .is_some_and(|args| args[0] == "minecraft:nope_feature")
    );
    assert!(has_text(
        &d,
        "Could not find registered feature type that matches name 'minecraft:nope_feature'"
    ));
}

const RECT_LAYOUT: &str = r#""feature_areas": [{"feature": "demo:y", "area_dimensions": [4, 4]}]"#;

#[test]
fn an_internal_type_is_refused_outside_a_base_game_pack() {
    let d = rejects(&doc("1.13.0", "rect_layout", RECT_LAYOUT), &cx());
    error_at(&d, "feature/internal_type", "minecraft:rect_layout");
    assert!(has_text(
        &d,
        "The feature uses the feature type 'minecraft:rect_layout', which is considered internal and thus not compatible with this engine version of the game."
    ));
}

#[test]
fn an_internal_type_loads_from_a_base_game_pack() {
    let feature = loads(&doc("1.13.0", "rect_layout", RECT_LAYOUT), &base_game());
    assert!(matches!(feature.value(), Feature::RectLayout(_)));
}

/// An unknown member refuses the feature, in the payload as in the description.
#[test]
fn an_unknown_member_anywhere_refuses_the_feature() {
    let d = rejects(
        &doc(
            "1.13.0",
            "ore_feature",
            r#""count": 1, "places_block": "minecraft:stone""#,
        ),
        &cx(),
    );
    error_at(
        &d,
        "core/child_not_valid",
        "minecraft:ore_feature/places_block",
    );
    let d = rejects(
        r#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:x", "extra": 1}, "count": 1}}"#,
        &cx(),
    );
    error_at(&d, "core/child_not_valid", "description/extra");
}

#[test]
fn a_wrong_type_refuses_the_feature() {
    let d = rejects(&doc("1.13.0", "ore_feature", r#""count": "4""#), &cx());
    error_at(&d, "core/invalid_type", "count");
}

/// An integer member takes an integral real as jsoncpp reads it (the vanilla geode writes
/// `"crack_point_offset": 2.0`), and refuses a real with a fraction.
#[test]
fn an_integral_real_is_read_as_an_integer() {
    loads(&doc("1.13.0", "ore_feature", r#""count": 4.0"#), &cx());
    let d = rejects(&doc("1.13.0", "ore_feature", r#""count": 4.5"#), &cx());
    error_at(&d, "core/invalid_type", "count");
}

/// Features are read through `JsonCppInput`, where a member written as `null` is absent: a
/// required one is missing, not of the wrong type.
#[test]
fn a_null_required_member_is_missing() {
    let json = doc(
        "1.21.40",
        "single_block_feature",
        r#""enforce_placement_rules": null, "enforce_survivability_rules": true, "places_block": "minecraft:stone""#,
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/required_child", "enforce_placement_rules");
}

/// The family declares `InputKind::JsonCpp`: an optional member written as `null` loads as
/// absent, and the information that marks it for the write-back is told once, at the member.
#[test]
fn a_null_optional_member_is_absent_and_told_once() {
    let json = doc(
        "1.21.40",
        "single_block_feature",
        &format!(r#""places_block": "minecraft:stone", {ENFORCE}, "randomize_rotation": null"#),
    );
    let document = loads(&json, &cx());
    let told: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/value_rewritten")
        .collect();
    assert_eq!(told.len(), 1, "{:#?}", document.diagnostics());
    assert!(
        told[0]
            .location
            .json_path
            .to_string()
            .ends_with("randomize_rotation")
    );
    match document.into_value() {
        Feature::SingleBlock(feature) => assert_eq!(feature.randomize_rotation, None),
        other => panic!("not a single block feature: {other:?}"),
    }
}
