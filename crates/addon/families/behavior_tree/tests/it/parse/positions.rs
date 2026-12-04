//! Positions, `[x, y, z]`: a block position of integers and a position of numbers.

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_family_behavior_tree::codes as bt_codes;
use bedrock_addon_family_behavior_tree::{Node, Param};

use super::super::common::*;

fn look_at(block_pos: &str) -> (Param<[i32; 3]>, Vec<String>) {
    let (Node::LookAt { block_pos, .. }, findings) = &root_of(&format!(
        r#"{{"minecraft:look_at": {{"block_pos": {block_pos}}}}}"#
    )) else {
        panic!()
    };
    let found = findings
        .iter()
        .map(|d| format!("{} {} {}", d.code.id(), d.severity, d.location.json_path))
        .collect();
    (block_pos.clone(), found)
}

fn move_to(block_pos: &str) -> (Param<[f32; 3]>, Diagnostics) {
    let (Node::MoveTo { pos, .. }, findings) = &root_of(&format!(
        r#"{{"minecraft:move_to": {{"block_pos": {block_pos}}}}}"#
    )) else {
        panic!()
    };
    (pos.clone(), findings.clone())
}

#[test]
fn a_block_position_is_an_array_of_exactly_three() {
    let at = format!("{ROOT}/minecraft:look_at/block_pos");
    let ignored = (
        param([0; 3], "target_block_pos"),
        vec![format!("core/literal_ignored info {at}")],
    );
    assert_eq!(look_at("[1, 2, 3]"), (param([1, 2, 3], ""), vec![]));
    assert_eq!(look_at("[1, 2]"), ignored);
    assert_eq!(look_at("[1, 2, 3, 4]"), ignored);
    assert_eq!(look_at("[]"), ignored);
    assert_eq!(look_at(r#"{"x": 1, "y": 2, "z": 3}"#), ignored);
    assert_eq!(look_at("7"), ignored);
}

/// A null element stays 0 and a bool is integral: each read so, and told (ours).
#[test]
fn a_null_or_bool_element_of_a_block_position_is_read_with_a_finding() {
    let at =
        |index: usize| format!("core/invalid_type info {ROOT}/minecraft:look_at/block_pos/{index}");
    assert_eq!(
        look_at("[null, true, -3]"),
        (param([0, 1, -3], ""), vec![at(0), at(1)])
    );
}

/// A real or any other value is not integral, in every position: 0, and the game's error.
#[test]
fn an_element_of_a_block_position_that_is_no_integer_is_0_with_an_error() {
    let not_integral = |index: usize| {
        format!("behavior_tree/expected_integral error {ROOT}/minecraft:look_at/block_pos/{index}")
    };
    assert_eq!(
        look_at("[1.5, 2.0, \"3\"]"),
        (
            param([0, 0, 0], ""),
            vec![not_integral(0), not_integral(1), not_integral(2)]
        )
    );
    assert_eq!(
        look_at("[1, 2, [3]]"),
        (param([1, 2, 0], ""), vec![not_integral(2)])
    );
}

/// The bad element stays 0 and the value still counts as read: the game's level-3 line, and
/// the tree loads, a kept error.
#[test]
fn a_bad_element_of_a_block_position_is_a_kept_error() {
    let (Node::LookAt { block_pos, .. }, findings) =
        &fixture_root("position_arrays", "bad_element.json")
    else {
        panic!()
    };
    assert_eq!(*block_pos, param([1, 0, 3], ""));
    let finding = one(
        findings,
        "behavior_tree/expected_integral",
        Severity::Error,
        &format!("{ROOT}/minecraft:look_at/block_pos/1"),
    );
    assert!(finding.kept);
    assert_eq!(finding.code, Code::from(&bt_codes::EXPECTED_INTEGRAL));
    assert_eq!(findings.len(), 1);
}

#[test]
fn a_position_of_numbers_is_read() {
    let (Node::MoveTo { pos, .. }, findings) = &fixture_root("position_arrays", "vec3.json") else {
        panic!()
    };
    assert_eq!(*pos, param([0.5, 4.0, 0.5], ""));
    silent(findings);
}

/// The `null` and the bool are read so, and told (ours, an information).
#[test]
fn a_null_or_bool_element_of_a_position_is_read_with_an_information() {
    let (pos, findings) = move_to("[1, null, true]");
    assert_eq!(pos, param([1.0, 0.0, 1.0], ""));
    for index in [1, 2] {
        one(
            &findings,
            "core/invalid_type",
            Severity::Info,
            &format!("{ROOT}/minecraft:move_to/block_pos/{index}"),
        );
    }
    assert_eq!(findings.len(), 2);
}

/// The game's level-3 line, and the tree loads: a kept error.
#[test]
fn an_element_of_a_position_that_is_no_number_is_0_with_a_kept_error() {
    let (pos, findings) = move_to(r#"[0.5, "y", 2]"#);
    assert_eq!(pos, param([0.5, 0.0, 2.0], ""));
    let finding = one(
        &findings,
        "behavior_tree/expected_number",
        Severity::Error,
        &format!("{ROOT}/minecraft:move_to/block_pos/1"),
    );
    assert!(finding.kept);
    assert_eq!(finding.code, Code::from(&bt_codes::EXPECTED_NUMBER));
    assert_eq!(finding.code.to_string(), "Expected Number.");
    assert_eq!(findings.len(), 1);
}

#[test]
fn a_position_of_two_numbers_is_ignored() {
    let (pos, findings) = move_to("[1, 2]");
    assert_eq!(pos, param([0.0; 3], "target_block_pos"));
    assert_eq!(kinds(&findings), ["core/literal_ignored"]);
}

#[test]
fn a_null_position_is_an_absent_one() {
    let (pos, findings) = move_to("null");
    assert_eq!(pos, param([0.0; 3], "target_block_pos"));
    silent(&findings);
}
