//! A parameter's literal member and its key member: which is read, the literal's type, and
//! the defaults a failed or absent literal leaves.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_family_behavior_tree::{Node, Param};

use super::super::common::*;

/// The findings of a root node of type `kind` as `code severity member`, the member's path
/// below the node's body.
fn found(kind: &str, findings: &Diagnostics) -> Vec<String> {
    let body = format!("{ROOT}/{kind}/");
    findings
        .iter()
        .map(|d| {
            let path = d.location.json_path.to_string();
            let member = path.strip_prefix(&body).unwrap_or(&path).to_owned();
            format!("{} {} {member}", d.code.id(), d.severity)
        })
        .collect()
}

/// `minecraft:wait_ticks`'s `num_of_ticks` read from `body`, and its findings.
fn wait_ticks(body: &str) -> (Param<i32>, Vec<String>) {
    let (Node::WaitTicks { ticks, .. }, findings) =
        &root_of(&format!(r#"{{"minecraft:wait_ticks": {body}}}"#))
    else {
        panic!()
    };
    (ticks.clone(), found("minecraft:wait_ticks", findings))
}

/// `minecraft:move_to`'s `distance_epsilon` read from `body`, and its findings.
fn epsilon(body: &str) -> (Param<f32>, Vec<String>) {
    let (
        Node::MoveTo {
            distance_epsilon, ..
        },
        findings,
    ) = &root_of(&format!(r#"{{"minecraft:move_to": {body}}}"#))
    else {
        panic!()
    };
    (
        distance_epsilon.clone(),
        found("minecraft:move_to", findings),
    )
}

/// `minecraft:wait`'s `wait_duration` read from `body`, and the codes of its findings.
fn wait(body: &str) -> (Param<i32>, Vec<&'static str>) {
    let (Node::Wait { seconds, .. }, findings) =
        &root_of(&format!(r#"{{"minecraft:wait": {body}}}"#))
    else {
        panic!()
    };
    (seconds.clone(), kinds(findings))
}

const DEFAULT: &str = "target_num_of_ticks";

/// No finding.
fn none() -> Vec<String> {
    Vec::new()
}

/// One finding of `code` at `severity` at the body's `member`.
fn one_at(code: &str, severity: &str, member: &str) -> Vec<String> {
    vec![format!("{code} {severity} {member}")]
}

/// The ignored literal's information at `num_of_ticks`.
fn ignored_ticks() -> Vec<String> {
    one_at("core/literal_ignored", "info", "num_of_ticks")
}

#[test]
fn an_integer_literal_fits_an_i32() {
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks": 2147483647}"#),
        (param(i32::MAX, ""), none())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks": -2147483648}"#),
        (param(i32::MIN, ""), none())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks": 2147483648}"#),
        (param(0, DEFAULT), ignored_ticks())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks": -2147483649}"#),
        (param(0, DEFAULT), ignored_ticks())
    );
}

/// A bool is integral and numeric: read as 0 or 1, and told (ours, an information at the
/// member).
#[test]
fn a_bool_literal_of_a_number_is_read_as_its_number_with_an_information() {
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks": false}"#),
        (
            param(0, ""),
            one_at("core/invalid_type", "info", "num_of_ticks")
        )
    );
    assert_eq!(
        epsilon(r#"{"distance_epsilon": true}"#),
        (
            param(1.0, ""),
            one_at("core/invalid_type", "info", "distance_epsilon")
        )
    );
    assert_eq!(
        wait(r#"{"wait_duration": true}"#),
        (param(1, ""), vec!["core/invalid_type"])
    );
    let fixture = "bool_and_real_literals";
    let (Node::WaitTicks { ticks, .. }, findings) = &fixture_root(fixture, "bool_int.json") else {
        panic!()
    };
    assert_eq!(*ticks, param(1, ""));
    one(
        findings,
        "core/invalid_type",
        Severity::Info,
        &format!("{ROOT}/minecraft:wait_ticks/num_of_ticks"),
    );
    let (
        Node::MoveTo {
            distance_epsilon, ..
        },
        findings,
    ) = &fixture_root(fixture, "bool_float.json")
    else {
        panic!()
    };
    assert_eq!(*distance_epsilon, param(0.0, ""));
    one(
        findings,
        "core/invalid_type",
        Severity::Info,
        &format!("{ROOT}/minecraft:move_to/distance_epsilon"),
    );
}

#[test]
fn an_integer_literal_of_another_type_is_ignored() {
    for body in [
        r#"{"num_of_ticks": 1e2}"#,
        r#"{"num_of_ticks": "7"}"#,
        r#"{"num_of_ticks": [7]}"#,
    ] {
        assert_eq!(
            wait_ticks(body),
            (param(0, DEFAULT), ignored_ticks()),
            "{body}"
        );
    }
}

/// A real is no integer: the literal is ignored with an information, and the default key
/// stands.
#[test]
fn a_real_integer_literal_is_ignored_with_an_information() {
    let (Node::WaitTicks { ticks, .. }, findings) =
        &fixture_root("bool_and_real_literals", "real_int.json")
    else {
        panic!()
    };
    assert_eq!(*ticks, param(0, DEFAULT));
    one(
        findings,
        "core/literal_ignored",
        Severity::Info,
        &format!("{ROOT}/minecraft:wait_ticks/num_of_ticks"),
    );
}

#[test]
fn a_null_literal_is_an_absent_one() {
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks": null}"#),
        (param(0, DEFAULT), none())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks": null, "num_of_ticks_id": "k"}"#),
        (param(0, "k"), none())
    );
}

/// The key member's text as vanilla's string conversion gives it; a value that is no string
/// is told (ours: an information at the key member).
#[test]
fn a_key_member_that_is_no_string_is_read_as_its_text_with_an_information() {
    let told = || one_at("core/invalid_type", "info", "num_of_ticks_id");
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks_id": null}"#),
        (param(0, DEFAULT), none())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks_id": true}"#),
        (param(0, "true"), told())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks_id": false}"#),
        (param(0, "false"), told())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks_id": 5}"#),
        (param(0, ""), told())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks_id": ["k"]}"#),
        (param(0, ""), told())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks_id": {}}"#),
        (param(0, ""), told())
    );
    assert_eq!(
        wait_ticks(r#"{"num_of_ticks_id": ""}"#),
        (param(0, ""), none())
    );
}

#[test]
fn a_float_literal_takes_any_number() {
    assert_eq!(
        epsilon(r#"{"distance_epsilon": 2}"#),
        (param(2.0, ""), none())
    );
    assert_eq!(
        epsilon(r#"{"distance_epsilon": -0.25}"#),
        (param(-0.25, ""), none())
    );
}

#[test]
fn a_float_literal_of_another_type_is_ignored() {
    assert_eq!(
        epsilon(r#"{"distance_epsilon": "1.5"}"#),
        (
            param(0.0, "target_distance_epsilon"),
            one_at("core/literal_ignored", "info", "distance_epsilon")
        )
    );
}

/// The literal failed, so `find_block`'s preset key is replaced by the key member's text: a
/// number is "".
#[test]
fn a_string_literal_of_another_type_is_ignored_and_the_key_member_names_the_entry() {
    let (Node::FindBlock { block_name, .. }, findings) =
        &root_of(r#"{"minecraft:find_block": {"block_name": 5, "block_name_id": 7}}"#)
    else {
        panic!()
    };
    assert_eq!(*block_name, param(String::new(), ""));
    one(
        findings,
        "core/literal_ignored",
        Severity::Info,
        &format!("{ROOT}/minecraft:find_block/block_name"),
    );
}

/// An empty string is a string: read, and the key is `find_block`'s preset.
#[test]
fn an_empty_string_literal_is_read() {
    let (Node::FindBlock { block_name, .. }, _) =
        &root_of(r#"{"minecraft:find_block": {"block_name": "", "block_name_id": "k"}}"#)
    else {
        panic!()
    };
    assert_eq!(*block_name, param(String::new(), "block_name"));
}

#[test]
fn a_bool_literal_of_another_type_is_ignored() {
    let (
        Node::Fly {
            should_be_flying, ..
        },
        findings,
    ) = &root_of(r#"{"minecraft:fly": {"should_be_flying_bool": 1}}"#)
    else {
        panic!()
    };
    assert_eq!(*should_be_flying, param(false, "should_be_flying"));
    one(
        findings,
        "core/literal_ignored",
        Severity::Info,
        &format!("{ROOT}/minecraft:fly/should_be_flying_bool"),
    );
}

/// The same member is read as text when it is no integer: a real, an array or an object is "".
#[test]
fn wait_duration_of_another_type_is_an_ignored_literal() {
    for body in [
        r#"{"wait_duration": 1.5}"#,
        r#"{"wait_duration": [1]}"#,
        r#"{"wait_duration": {}}"#,
    ] {
        assert_eq!(
            wait(body),
            (param(0, ""), vec!["core/literal_ignored"]),
            "{body}"
        );
    }
}

#[test]
fn a_null_or_empty_wait_duration_is_the_default_key_or_the_empty_one() {
    assert_eq!(
        wait(r#"{"wait_duration": null}"#),
        (param(0, "duration"), vec![])
    );
    assert_eq!(wait(r#"{"wait_duration": ""}"#), (param(0, ""), vec![]));
}

/// A search radius that failed is 32, with an information; the block name keeps its defaults.
#[test]
fn a_failed_search_radius_is_32() {
    let (
        Node::FindBlock {
            block_name,
            search_radius,
            ..
        },
        findings,
    ) = &fixture_root("search_radius_fallback", "far.json")
    else {
        panic!()
    };
    assert_eq!(*search_radius, param(32, "target_search_radius"));
    assert_eq!(*block_name, param(String::new(), "block_name"));
    one(
        findings,
        "core/literal_ignored",
        Severity::Info,
        &format!("{ROOT}/minecraft:find_block/search_radius"),
    );
    assert_eq!(findings.len(), 1);
}
