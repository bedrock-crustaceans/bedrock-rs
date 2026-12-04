//! `minecraft:fly`: its two bool literals are one value in the game, the one read last.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_family_behavior_tree::{Node, Param};

use super::super::common::*;

const THROW_KEY: &str = "should_throw_event_if_no_state_change_necessary";

/// The two parameters of the fly tree in fixture file `file`, and its findings.
fn fly_fixture(file: &str) -> (Param<bool>, Param<bool>, Diagnostics) {
    let (
        Node::Fly {
            should_be_flying,
            throw_if_no_change,
            ..
        },
        findings,
    ) = &fixture_root("fly_literal_alias", file)
    else {
        panic!("{file}")
    };
    (
        should_be_flying.clone(),
        throw_if_no_change.clone(),
        findings.clone(),
    )
}

#[test]
fn the_fly_alias_is_reported_once_and_only_when_both_literals_are_read() {
    const FLYING: &str = "should_be_flying_bool";
    const THROW: &str = "should_throw_event_if_no_state_change_necessary_bool";

    let fly = |body: &str| {
        let (
            Node::Fly {
                should_be_flying,
                throw_if_no_change,
                ..
            },
            findings,
        ) = &root_of(&format!(r#"{{"minecraft:fly": {body}}}"#))
        else {
            panic!()
        };
        let found: Vec<String> = findings
            .iter()
            .map(|d| d.location.json_path.to_string())
            .collect();
        assert!(
            findings
                .iter()
                .all(|d| d.code.id() == "core/literal_ignored")
        );
        (should_be_flying.clone(), throw_if_no_change.clone(), found)
    };
    let at = |key: &str| format!("{ROOT}/minecraft:fly/{key}");
    // both read, the same value: the flying literal is still the overwritten one
    assert_eq!(
        fly(&format!(r#"{{"{FLYING}": true, "{THROW}": true}}"#)),
        (param(true, ""), param(true, ""), vec![at(FLYING)])
    );
    assert_eq!(
        fly(&format!(r#"{{"{FLYING}": false, "{THROW}": true}}"#)),
        (param(true, ""), param(true, ""), vec![at(FLYING)])
    );
    // a flying literal of the wrong type is the ignored literal's finding, once
    assert_eq!(
        fly(&format!(
            r#"{{"{FLYING}": "yes", "{THROW}": true, "should_be_flying_id": "k"}}"#
        )),
        (param(true, "k"), param(true, ""), vec![at(FLYING)])
    );
    // a throw literal of the wrong type overwrites nothing
    assert_eq!(
        fly(&format!(r#"{{"{FLYING}": true, "{THROW}": 0}}"#)),
        (param(true, ""), param(true, THROW_KEY), vec![at(THROW)])
    );
    assert_eq!(
        fly(
            r#"{"should_throw_event_if_no_state_change_necessary_id": "t", "should_be_flying_id": "f"}"#
        ),
        (param(false, "f"), param(false, "t"), vec![])
    );
}

/// The throw literal, read last, replaces the flying literal: the flying literal is told as
/// ignored.
#[test]
fn the_throw_literal_replaces_the_flying_literal() {
    let (flying, throw, findings) = fly_fixture("both.json");
    assert_eq!((flying, throw), (param(false, ""), param(false, "")));
    one(
        &findings,
        "core/literal_ignored",
        Severity::Info,
        &format!("{ROOT}/minecraft:fly/should_be_flying_bool"),
    );
    assert_eq!(findings.len(), 1);
}

/// One fly literal alone is read, and the other parameter keeps its default key.
#[test]
fn one_fly_literal_alone_leaves_the_other_parameter_at_its_default() {
    let (flying, throw, findings) = fly_fixture("throw_only.json");
    assert_eq!(
        (flying, throw),
        (param(true, "should_be_flying"), param(true, ""))
    );
    silent(&findings);
    let (flying, throw, findings) = fly_fixture("flying_only.json");
    assert_eq!((flying, throw), (param(true, ""), param(true, THROW_KEY)));
    silent(&findings);
}

/// A `null` fly literal is an absent one, as for every other literal: no finding, the key
/// member is read, and it overwrites nothing.
#[test]
fn a_null_fly_literal_is_an_absent_one() {
    let (
        Node::Fly {
            should_be_flying,
            throw_if_no_change,
            ..
        },
        findings,
    ) = &root_of(
        r#"{"minecraft:fly": {"should_be_flying_bool": null, "should_be_flying_id": "f", "should_throw_event_if_no_state_change_necessary_bool": null}}"#,
    )
    else {
        panic!()
    };
    silent(findings);
    assert_eq!(*should_be_flying, param(false, "f"));
    assert_eq!(*throw_if_no_change, param(false, THROW_KEY));
    // beside a read flying literal, a null throw literal overwrites nothing
    let (
        Node::Fly {
            should_be_flying, ..
        },
        findings,
    ) = &root_of(
        r#"{"minecraft:fly": {"should_be_flying_bool": true, "should_throw_event_if_no_state_change_necessary_bool": null}}"#,
    )
    else {
        panic!()
    };
    silent(findings);
    assert_eq!(*should_be_flying, param(true, ""));
}
