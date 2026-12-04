//! The culling rules a block names against the block's geometry: the bone and the cube of each
//! rule's `geometry_part`.

use bedrock_addon::diagnostic::{Phase, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::block_culling::{
    BLOCK, GEOMETRY, GEOMETRY_FILE, NAMED, RULES, WHOLE_BODY, block, block_with, culling, linked,
    of_kind,
};
use super::common::told;
use crate::link::common::{behavior_pack, hosted, link, link_with, resource_pack, stacks_of};

fn cube(bone: &str, cube: u32) -> String {
    format!(
        r#"{{"geometry_part": {{"bone": "{bone}", "cube": {cube}, "face": "up"}}, "direction": "up"}}"#
    )
}

#[test]
fn a_bone_of_the_geometry_is_no_finding_whatever_its_case() {
    // The geometry keeps its bones by their lower-cased names.
    let rules = culling(
        r#"{"geometry_part": {"bone": "body"}, "direction": "up"}, {"geometry_part": {"bone": "BODY", "cube": 1, "face": "up"}, "direction": "down"}, {"geometry_part": {"bone": "arm"}, "direction": "north"}"#,
    );
    let found = linked(&block(NAMED), &rules);
    assert_eq!(of_kind(&found, "bone"), []);
    assert_eq!(of_kind(&found, "cube"), []);
}

#[test]
fn a_bone_the_geometry_lacks_is_a_kept_error_at_the_rule() {
    let rules = culling(&format!(
        r#"{WHOLE_BODY}, {{"geometry_part": {{"bone": "ghost"}}, "direction": "down"}}"#
    ));
    let found = linked(&block(NAMED), &rules);
    // The game logs the miss at level 3
    // and goes on with the next rule: a kept error.
    assert_eq!(
        of_kind(&found, "bone"),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            Phase::Link,
            "rp 2".to_owned(),
            RULES.to_owned(),
            "minecraft:block_culling_rules/rules/1/geometry_part/bone".to_owned(),
            "bone",
            "ghost".to_owned()
        )]
    );
    let text: Vec<String> = found
        .iter()
        .filter(|finding| told(finding).6 == "bone")
        .map(|finding| finding.code.to_string())
        .collect();
    assert_eq!(text, ["Did not find any bones with name `ghost`"]);
    assert!(found.iter().filter(|f| told(f).6 == "bone").all(|f| f.kept));
}

#[test]
fn a_cube_beyond_the_bone_s_cubes_is_a_kept_error_at_the_rule() {
    // `body` has two cubes: 1 is the last one inside, 2 the first one beyond; `Arm` has
    // none, so its cube 0 is beyond.
    let rules = culling(&format!(
        "{}, {}, {}",
        cube("body", 1),
        cube("arm", 0),
        r#"{"geometry_part": {"bone": "body", "cube": 2, "face": "down"}, "direction": "down"}"#
    ));
    let found = linked(&block(NAMED), &rules);
    // Level 3, then the next rule: a kept error.
    assert_eq!(
        of_kind(&found, "cube"),
        [
            (
                "core/invalid_value_worded",
                Severity::Error,
                Phase::Link,
                "rp 2".to_owned(),
                RULES.to_owned(),
                "minecraft:block_culling_rules/rules/1/geometry_part/cube".to_owned(),
                "cube",
                "0".to_owned()
            ),
            (
                "core/invalid_value_worded",
                Severity::Error,
                Phase::Link,
                "rp 2".to_owned(),
                RULES.to_owned(),
                "minecraft:block_culling_rules/rules/2/geometry_part/cube".to_owned(),
                "cube",
                "2".to_owned()
            )
        ]
    );
    assert!(found.iter().filter(|f| told(f).6 == "cube").all(|f| f.kept));
    let text: Vec<String> = found
        .iter()
        .filter(|finding| told(finding).6 == "cube")
        .map(|finding| finding.code.to_string())
        .collect();
    assert_eq!(
        text,
        [
            "Cube index `0` is out of bounds for schematic part `arm`",
            "Cube index `2` is out of bounds for schematic part `body`"
        ]
    );
}

#[test]
fn a_geometry_no_pack_defines_has_no_bones_to_compare_with() {
    // The game's own geometry, with a host and without: its bones are not known.
    let lamp = block(NAMED).replace("geometry.lamp", "minecraft:geometry.full_block");
    let rules = culling(r#"{"geometry_part": {"bone": "ghost"}, "direction": "up"}"#);
    let found = link(&[(BLOCK, &lamp)], &[(RULES, &rules)]);
    assert_eq!(of_kind(&found, "bone"), []);
    let found = link_with(
        &[(BLOCK, &lamp)],
        &[(RULES, &rules)],
        hosted(&[("geometry", "minecraft:geometry.full_block")]),
        LinkOptions::default(),
    );
    assert_eq!(of_kind(&found, "bone"), []);
}

#[test]
fn a_rule_two_blocks_use_is_told_once_and_each_permutation_s_geometry_is_checked() {
    // The base geometry has `body`; the permutation's geometry is another one without it.
    let other = GEOMETRY
        .replace("geometry.lamp", "geometry.other")
        .replace(r#""name": "body""#, r#""name": "trunk""#);
    let lamp = block_with(
        NAMED,
        r#", "permutations": [{"condition": "true", "components": {"minecraft:geometry": {"identifier": "geometry.other", "culling": "demo:lamp_culling"}, "minecraft:material_instances": {"*": {"texture": "lamp"}}}}]"#,
    );
    let second = lamp.replace("demo:lamp\"}", "demo:lantern\"}");
    let found = link(
        &[(BLOCK, &lamp), ("blocks/lantern.json", &second)],
        &[
            (GEOMETRY_FILE, GEOMETRY),
            ("models/blocks/other.geo.json", &other),
            (RULES, &culling(WHOLE_BODY)),
        ],
    );
    let told = of_kind(&found, "bone");
    assert_eq!(told.len(), 1, "{found:#?}");
    assert_eq!(told[0].7, "body");
}

#[test]
fn the_rules_of_the_highest_pack_are_the_ones_checked() {
    let set = stacks_of(
        vec![behavior_pack(1, &[(BLOCK, &block(NAMED))])],
        vec![
            resource_pack(3, &[(RULES, &culling(WHOLE_BODY))]),
            resource_pack(
                2,
                &[
                    (GEOMETRY_FILE, GEOMETRY),
                    (
                        RULES,
                        &culling(r#"{"geometry_part": {"bone": "ghost"}, "direction": "up"}"#),
                    ),
                ],
            ),
        ],
        LoadOptions::default(),
    );
    let found = set.link();
    assert_eq!(of_kind(&found, "bone"), []);
}
