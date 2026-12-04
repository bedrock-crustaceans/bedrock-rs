//! `scripts` as the family reads it through its version structs: the members each version and
//! each engine declares, and `variables`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion};

use crate::common::*;

/// `scripts.hide_held_items`, a member of format 1.26.0 from engine 1.26.30.
const HIDE_HELD_ITEMS: &str = r#""scripts": {"hide_held_items": "variable.x"}"#;

/// A context whose engine is `a.b.c`.
fn at_engine(a: u16, b: u16, c: u16) -> bedrock_addon_core::load::LoadContext {
    let mut cx = cx();
    cx.engine_version = FormatVersion::new(a, b, c);
    cx
}

#[test]
fn an_undeclared_script_is_refused_at_every_version() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let d = rejected(attachable(
            &ghost(version, r#""scripts": {"My_Script": "1.0"}"#),
            &cx(),
        ));
        expect(&d, NOT_VALID, Severity::Error, &child("My_Script"));
        expect_at(
            &d,
            NOT_VALID,
            Severity::Error,
            &format!("{PAYLOAD}/description/scripts/My_Script"),
        );
    }
}

/// `variables` requires one `variable.[a-zA-Z_][a-zA-Z0-9_]*` child.
#[test]
fn an_empty_variables_is_refused() {
    for version in ["1.10.0", "1.26.0"] {
        let d = rejected(attachable(
            &ghost(version, r#""scripts": {"variables": {}}"#),
            &cx(),
        ));
        expect(
            &d,
            "core/required_child",
            Severity::Error,
            "Required child variable.[a-zA-Z_][a-zA-Z0-9_]* not found",
        );
    }
}

/// The value must match `public`, in that case.
#[test]
fn a_variable_that_is_not_public_is_refused() {
    let members = r#""scripts": {"variables": {"variable.foo": "Public"}}"#;
    for version in ["1.10.0", "1.26.0"] {
        let d = rejected(attachable(&ghost(version, members), &cx()));
        expect(
            &d,
            "core/not_allowed_regex",
            Severity::Error,
            "Value 'Public' not allowed.  Must match at least one of the following regex patterns: public",
        );
    }
}

#[test]
fn a_public_variable_loads_silently() {
    let members = r#""scripts": {"variables": {"variable.foo": "public"}}"#;
    for version in ["1.10.0", "1.26.0"] {
        silent(loaded(attachable(&ghost(version, members), &cx())).diagnostics());
    }
}

#[test]
fn a_variables_key_that_is_no_variable_name_is_refused() {
    let members = r#""scripts": {"variables": {"foo": "public"}}"#;
    for version in ["1.10.0", "1.26.0"] {
        let d = rejected(attachable(&ghost(version, members), &cx()));
        expect(&d, NOT_VALID, Severity::Error, &child("foo"));
    }
}

#[test]
fn variables_is_no_member_of_1_8_0() {
    let members = r#""scripts": {"variables": {"variable.foo": "public"}}"#;
    let d = rejected(attachable(&ghost("1.8.0", members), &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("variables"));
}

#[test]
fn hide_held_items_is_read_at_the_engine_this_crate_tracks() {
    assert!(ENGINE_VERSION >= FormatVersion::new(1, 26, 30));
    let document = loaded(attachable(&ghost("1.26.0", HIDE_HELD_ITEMS), &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert!(scripts.hide_held_items.is_some());
}

#[test]
fn hide_held_items_is_declared_from_engine_1_26_30() {
    loaded(attachable(
        &ghost("1.26.0", HIDE_HELD_ITEMS),
        &at_engine(1, 26, 30),
    ));
}

#[test]
fn hide_held_items_is_refused_below_engine_1_26_30() {
    let d = rejected(attachable(
        &ghost("1.26.0", HIDE_HELD_ITEMS),
        &at_engine(1, 26, 20),
    ));
    expect(&d, NOT_VALID, Severity::Error, &child("hide_held_items"));
}

#[test]
fn hide_held_items_is_no_member_below_format_1_26_0_at_any_engine() {
    for cx in [cx(), at_engine(1, 26, 20)] {
        let d = rejected(attachable(&ghost("1.10.0", HIDE_HELD_ITEMS), &cx));
        expect(&d, NOT_VALID, Severity::Error, &child("hide_held_items"));
    }
}
