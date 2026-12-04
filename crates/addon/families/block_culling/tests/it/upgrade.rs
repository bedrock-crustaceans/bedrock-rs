//! A 1.20.60 document upgraded to 1.21.80: every rule gains `cull_against_full_and_opaque`
//! and no condition.

use bedrock_addon_core::id::CullingRulesId;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_block_culling::{Facing, GeometryPart, Rule};
use bedrock_addon_test_support::json::strict as json;

use crate::common::{fixture, floor, latest, loads};

fn id(text: &str) -> CullingRulesId {
    CullingRulesId::new(text).unwrap()
}

/// The 1.20.60 document of vanilla `BlockCullingR20U6Json_ParseWithCereal_ExpectPUVBlockCullingCorrect`.
fn basic_1_20_60() -> String {
    fixture("upgrade/basic_1_20_60.before.json")
}

/// The docs' sushi example at 1.20.60: two face rules and one whole-bone rule.
fn sushi_1_20_60() -> String {
    floor(&[
        r#"{"geometry_part": {"bone": "bb_main", "cube": 0, "face": "up"}, "direction": "up"}"#,
        r#"{"geometry_part": {"bone": "bb_main", "cube": 0, "face": "down"}, "direction": "down"}"#,
        r#"{"geometry_part": {"bone": "rice"}, "direction": "west"}"#,
    ])
}

#[test]
fn a_1_20_60_document_gains_the_flag_and_no_condition() {
    // The game's test: "Expected culling against full and opaque to be the default value of
    // true", "Expected the condition to be default value of nullopt", then an empty log.
    let document = loads(&basic_1_20_60());
    assert_eq!(document.description.identifier, id("test:culling_parsing"));
    assert_eq!(
        document.rules,
        [Rule {
            condition: None,
            cull_against_full_and_opaque: Some(true),
            geometry_part: GeometryPart::cube_face("root_bone", 0, Facing::North),
            direction: Facing::North,
        }]
    );
}

#[test]
fn an_upgraded_document_keeps_its_version_and_is_marked_upgraded() {
    let document = loads(&basic_1_20_60());
    assert_eq!(
        document.source_format_version,
        FormatVersion::new(1, 20, 60)
    );
    assert!(document.version().upgraded);
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 20, 60));
}

#[test]
fn an_upgraded_document_is_written_at_1_21_80() {
    let document = loads(&basic_1_20_60());
    assert_eq!(
        json(&document.to_json().unwrap()),
        json(&fixture("upgrade/basic_1_20_60.after.json"))
    );
}

#[test]
fn every_part_and_direction_of_a_1_20_60_document_is_copied() {
    let document = loads(&sushi_1_20_60());
    let parts: Vec<(&GeometryPart, Facing)> = document
        .rules
        .iter()
        .map(|rule| (&rule.geometry_part, rule.direction))
        .collect();
    assert_eq!(
        parts,
        [
            (
                &GeometryPart::cube_face("bb_main", 0, Facing::Up),
                Facing::Up
            ),
            (
                &GeometryPart::cube_face("bb_main", 0, Facing::Down),
                Facing::Down
            ),
            (&GeometryPart::whole_bone("rice"), Facing::West),
        ]
    );
    // The whole-bone rule keeps `cube` and `face` absent.
    assert_eq!(document.rules[2].geometry_part.cube, None);
    assert_eq!(document.rules[2].geometry_part.face, None);
    for rule in &document.rules {
        assert_eq!(rule.condition, None);
        assert_eq!(rule.cull_against_full_and_opaque, Some(true));
    }
}

#[test]
fn an_upgraded_whole_bone_rule_is_written_without_cube_and_face() {
    let written = json(&loads(&sushi_1_20_60()).to_json().unwrap());
    let part = &written.as_object().unwrap()["minecraft:block_culling_rules"]
        .as_object()
        .unwrap()["rules"]
        .as_array()
        .unwrap()[2]
        .as_object()
        .unwrap()["geometry_part"];
    assert_eq!(part, &json(r#"{"bone": "rice"}"#));
}

#[test]
fn an_empty_rule_list_upgrades_and_loads() {
    assert!(loads(&floor(&[])).rules.is_empty());
    assert!(loads(&latest(&[])).rules.is_empty(), "at 1.21.80 too");
}

#[test]
fn an_upgraded_empty_rule_list_is_written_at_1_21_80() {
    let written = loads(&floor(&[])).to_json().unwrap();
    assert_eq!(
        json(&written),
        json(
            r#"{"format_version": "1.21.80", "minecraft:block_culling_rules": {"description": {"identifier": "test:culling_parsing"}, "rules": []}}"#
        )
    );
}
