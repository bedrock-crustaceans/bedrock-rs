//! The scripts of an atomic client entity compile when it loads: `initialize` and
//! `pre_animation` take assignments, neither queries nor random.
#![cfg(feature = "molang")]

use std::sync::Arc;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::MolangCheck;

use crate::common::*;

/// The fixtures' context with the Molang compile check on, as `bedrock_addon` loads with its
/// `molang` feature.
fn checking() -> bedrock_addon_core::load::LoadContext {
    let mut cx = cx();
    cx.molang = Some(Arc::new(MolangCheck::new()));
    cx
}

/// What the loader of the game refuses: the file is dropped, with the compiler's line at the
/// script and the entity's own line at its description.
#[test]
fn a_query_in_pre_animation_rejects_the_entity() {
    let members = r#""scripts": {"pre_animation": ["v.foo = query.anything;"]}"#;
    let d = rejected(atomic(&wisp(members, ""), &checking()));
    expect_at(
        &d,
        "core/invalid_molang",
        Severity::Error,
        &format!("{DESCRIPTION}/scripts/pre_animation/0"),
    );
    expect_at(
        &d,
        "entity_client_atomic/contains_invalid_molang",
        Severity::Error,
        DESCRIPTION,
    );
}

#[test]
fn an_assignment_in_initialize_and_pre_animation_loads() {
    for member in ["initialize", "pre_animation"] {
        let members = format!(r#""scripts": {{"{member}": ["v.foo = 1;"]}}"#);
        let document = loaded(atomic(&wisp(&members, ""), &checking()));
        silent(document.diagnostics());
    }
}

#[test]
fn random_in_pre_animation_rejects_the_entity() {
    let members = r#""scripts": {"pre_animation": ["v.x = math.random(0, 1);"]}"#;
    let d = rejected(atomic(&wisp(members, ""), &checking()));
    expect_at(
        &d,
        "core/invalid_molang",
        Severity::Error,
        &format!("{DESCRIPTION}/scripts/pre_animation/0"),
    );
}

/// Without the compile check the scripts stay text, as before.
#[test]
fn without_the_compile_check_a_script_is_not_refused() {
    let members = r#""scripts": {"pre_animation": ["v.x = query.not_a_query;", "1 +"]}"#;
    let document = loaded(atomic(&wisp(members, ""), &cx()));
    let scripts = document.description.scripts.as_ref().unwrap();
    assert_eq!(scripts.pre_animation.as_ref().unwrap()[1].as_str(), "1 +");
}
