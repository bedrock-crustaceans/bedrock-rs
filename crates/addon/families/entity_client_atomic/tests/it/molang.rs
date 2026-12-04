//! The scripts of an atomic client entity are plain strings: the family compiles no Molang.

use std::sync::Arc;

use bedrock_addon_core::molang::MolangCheck;

use crate::common::*;

/// With the Molang compile check on, as `bedrock_addon` loads with its `molang` feature.
#[test]
fn the_scripts_are_not_compiled() {
    let mut cx = cx();
    cx.molang = Some(Arc::new(MolangCheck::new()));
    let members = r#""scripts": {"pre_animation": ["variable.x = query.not_a_query;", "1 +"], "initialize": ["{"]}"#;
    let document = loaded(atomic(&wisp(members, ""), &cx));
    silent(document.diagnostics());
    let scripts = document.description.scripts.as_ref().unwrap();
    assert_eq!(scripts.pre_animation.as_ref().unwrap()[1], "1 +");
}
