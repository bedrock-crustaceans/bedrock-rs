//! The documents that load at 1.21.80, and what their rules hold.

use bedrock_addon_core::id::CullingRulesId;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_block_culling::{Condition, Facing, GeometryPart, Rule};

use crate::common::{VANILLA, base_game, fixture, floor, latest, load_in, loads};

fn id(text: &str) -> CullingRulesId {
    CullingRulesId::new(text).unwrap()
}

#[test]
fn a_1_21_80_rule_holds_its_condition_and_flag() {
    // Vanilla `BlockCullingR21U8Json_…`.
    let document = loads(&fixture("condition_and_flag_at_1_21_80.json"));
    assert_eq!(
        document.rules,
        [Rule {
            condition: Some(Condition::SameCullingLayer),
            cull_against_full_and_opaque: Some(false),
            geometry_part: GeometryPart::cube_face("root_bone", 0, Facing::North),
            direction: Facing::North,
        }]
    );
    assert!(!document.version().upgraded);
}

#[test]
fn a_1_21_80_rule_without_condition_or_flag_keeps_both_absent() {
    // Vanilla `BlockCullingR21U8WithNoConditionJson_…`: condition absent, flag `true`.
    let document = loads(&fixture("no_condition_at_1_21_80.json"));
    let rule = &document.rules[0];
    assert_eq!(rule.condition, None);
    assert_eq!(
        rule.cull_against_full_and_opaque, None,
        "not written, not invented"
    );
}

#[test]
fn each_condition_is_read_by_its_name() {
    let rule = |condition: &str, bone: &str| {
        format!(
            r#"{{"condition": "{condition}", "geometry_part": {{"bone": "{bone}"}}, "direction": "up"}}"#
        )
    };
    let rules = [
        rule("same_culling_layer", "a"),
        rule("same_block", "b"),
        rule("same_block_permutation", "c"),
    ];
    let rules: Vec<&str> = rules.iter().map(String::as_str).collect();
    let document = loads(&latest(&rules));
    let conditions: Vec<Option<Condition>> =
        document.rules.iter().map(|rule| rule.condition).collect();
    assert_eq!(
        conditions,
        [
            Some(Condition::SameCullingLayer),
            Some(Condition::SameBlock),
            Some(Condition::SameBlockPermutation)
        ]
    );
}

#[test]
fn the_game_s_loader_perf_rules_load_with_six_rules() {
    let document = loads(&fixture("vanilla/loader_perf.json"));
    assert_eq!(
        document.description.identifier,
        id("puv_perf:block_culling_test")
    );
    assert_eq!(document.rules.len(), 6);
    assert!(
        document
            .rules
            .iter()
            .all(|r| r.geometry_part.bone == "root_bone")
    );
    assert_eq!(
        document.rules[2],
        Rule::new(
            GeometryPart::cube_face("root_bone", 1, Facing::South),
            Facing::East
        )
    );
    let directions: Vec<Facing> = document.rules.iter().map(|r| r.direction).collect();
    assert_eq!(
        directions,
        [
            Facing::South,
            Facing::North,
            Facing::East,
            Facing::West,
            Facing::Up,
            Facing::Down
        ]
    );
}

#[test]
fn vanilla_s_own_files_load_from_a_base_game_pack() {
    for name in VANILLA {
        let text = fixture(&format!("vanilla/{name}.culling.json"));
        let document =
            load_in(&text, &base_game()).unwrap_or_else(|r| panic!("{name}: {:#?}", r.diagnostics));
        assert!(document.diagnostics().is_empty(), "{name}");
        assert_eq!(
            document.description.identifier.as_str(),
            format!("minecraft:culling.{name}")
        );
        assert!(!document.rules.is_empty(), "{name}");
        assert_eq!(
            document.source_format_version,
            FormatVersion::new(1, 20, 60)
        );
    }
}

/// `experimental_y_2026_drop_4/block_culling/icicle_base.culling.json` of 1.26.60 (the drop's
/// one culling file, format 1.20.60): its five rules, one per face of the matching bone.
#[test]
fn the_drop_4_icicle_base_has_a_rule_per_face() {
    let text = fixture("vanilla/icicle_base.culling.json");
    let document = load_in(&text, &base_game()).unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
    let directions: Vec<Facing> = document.rules.iter().map(|r| r.direction).collect();
    assert_eq!(
        directions,
        [
            Facing::Up,
            Facing::North,
            Facing::South,
            Facing::West,
            Facing::East
        ]
    );
}

/// A document with `count` rules, each a face of its own cube.
fn many_rules(count: usize) -> String {
    let rules: Vec<String> = (0..count)
        .map(|cube| {
            format!(
                r#"{{"condition": "same_block", "geometry_part": {{"bone": "b{}", "cube": {cube}, "face": "up"}}, "direction": "down"}}"#,
                cube % 7
            )
        })
        .collect();
    let rules: Vec<&str> = rules.iter().map(String::as_str).collect();
    crate::common::document("1.21.80", "demo:many", &rules)
}

/// A document of many rules loads with every rule, in order. (What the rule checks cost is
/// measured on the checks themselves: `src/cost.rs`.)
#[test]
fn a_document_of_many_rules_loads_every_rule() {
    let count = 300;
    let document = loads(&many_rules(count));
    assert_eq!(document.description.identifier, id("demo:many"));
    assert_eq!(document.rules.len(), count);
    assert_eq!(document.rules[count - 1].geometry_part.cube, Some(299));
    assert_eq!(document.rules[count - 1].direction, Facing::Down);
}

#[test]
fn a_repeated_member_is_read_as_its_last_value() {
    // the last value of a duplicate member is the member.
    let json = floor(&[
        r#"{"geometry_part": {"bone": "a", "bone": "b"}, "direction": "sideways", "direction": "up"}"#,
    ]);
    let document = loads(&json);
    assert_eq!(document.rules[0].geometry_part.bone, "b");
}
