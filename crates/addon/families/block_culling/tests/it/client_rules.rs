//! The client's view of a rule (`CullingRule`): the numbers it gives a facing and a condition,
//! and the sentinels of a whole-bone rule.

use bedrock_addon_family_block_culling::{Condition, CullingRule, Facing};

use crate::common::{BONE1_EAST, fixture, latest, loads};

#[test]
fn a_rule_s_condition_and_flag_reach_the_client_rule() {
    let document = loads(&fixture("condition_and_flag_at_1_21_80.json"));
    let client = document.rules[0].to_client_rule();
    assert_eq!(client.condition, Some(0));
    assert!(!client.cull_against_full_and_opaque);
}

#[test]
fn a_rule_without_the_flag_culls_against_full_and_opaque_on_the_client() {
    // Vanilla `BlockCullingR21U8WithNoConditionJson_…`: condition absent, flag `true`.
    let document = loads(&fixture("no_condition_at_1_21_80.json"));
    let rule = &document.rules[0];
    assert!(rule.culls_against_full_and_opaque(), "the client's default");
    assert_eq!(rule.to_client_rule().condition, None);
    assert!(rule.to_client_rule().cull_against_full_and_opaque);
}

#[test]
fn each_condition_has_the_client_s_number() {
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
    let converted: Vec<Option<u8>> = loads(&latest(&rules))
        .to_client_rules()
        .iter()
        .map(|rule| rule.condition)
        .collect();
    assert_eq!(converted, [Some(0), Some(1), Some(2)]);
    assert_eq!(Condition::SameCullingLayer as i32, 1);
    assert_eq!(Condition::SameBlockPermutation as i32, 3);
}

#[test]
fn the_client_view_of_a_rule_is_the_game_s() {
    // Vanilla `BlockCullingPuVData_ParseToCullingData_ExpectSuccess`, rebuilt as JSON.
    let document = loads(&latest(&[
        BONE1_EAST,
        r#"{"geometry_part": {"bone": "bone2"}, "direction": "south"}"#,
    ]));
    assert_eq!(
        document.description.identifier.as_str(),
        "test:culling_parsing"
    );
    let converted = document.to_client_rules();
    assert_eq!(converted.len(), 2);
    let CullingRule {
        neighbor_to_check,
        condition,
        cull_against_full_and_opaque,
        bone,
        cube_index,
        face_to_cull,
        ..
    } = &converted[0];
    assert_eq!(*neighbor_to_check, Facing::North.number());
    assert_eq!(*condition, None);
    assert!(*cull_against_full_and_opaque);
    assert_eq!(bone, "bone1");
    assert_eq!(*cube_index, 2);
    assert_eq!(*face_to_cull, Facing::East.number());
    assert_eq!(converted[1].bone, "bone2");
    assert_eq!(converted[1].cube_index, -1);
    assert_eq!(converted[1].face_to_cull, 6);
    assert_eq!(converted[1].neighbor_to_check, Facing::South.number());
}

#[test]
fn a_whole_bone_rule_has_the_client_s_sentinels() {
    let document = loads(&latest(&[
        r#"{"geometry_part": {"bone": "b"}, "direction": "east"}"#,
    ]));
    let converted = &document.to_client_rules()[0];
    assert_eq!(converted.cube_index, -1);
    assert_eq!(converted.face_to_cull, 6);
    assert_eq!(converted.neighbor_to_check, 5);
    assert_eq!(converted.bone, "b");
}

#[test]
fn a_facing_has_the_game_s_name_and_number() {
    let facings: Vec<(&str, u8)> = Facing::ALL.iter().map(|f| (f.name(), f.number())).collect();
    assert_eq!(
        facings,
        [
            ("down", 0),
            ("up", 1),
            ("north", 2),
            ("south", 3),
            ("west", 4),
            ("east", 5)
        ]
    );
    for facing in Facing::ALL {
        assert_eq!(Facing::from_name(facing.name()), Some(facing));
    }
    assert_eq!(Facing::from_name("North"), None, "names compare as written");
}

#[test]
fn a_condition_is_found_by_its_name() {
    for condition in Condition::ALL {
        assert_eq!(Condition::from_name(condition.name()), Some(condition));
    }
    assert_eq!(Condition::from_name("not_defined"), None);
}
