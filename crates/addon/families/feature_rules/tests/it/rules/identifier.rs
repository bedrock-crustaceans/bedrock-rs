//! The identifier's namespace syntax and file name are checked against the file, logged and the
//! rule kept.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::load::LoadContext;

use crate::common::*;

/// Loads the identifier fixture `name` at its own path.
fn identifier_fixture(
    name: &'static str,
    path: &'static str,
) -> bedrock_addon_core::document::Document<bedrock_addon_family_feature_rules::FeatureRule> {
    let text = fixture(&format!("identifier/{name}"));
    load_at(path, &text, &LoadContext::detached())
        .unwrap_or_else(|rejected| panic!("{name}: {:#?}", rejected.diagnostics))
}

#[test]
fn an_identifier_without_a_namespace_is_logged_and_the_rule_loads() {
    let document = identifier_fixture("nonamespace.json", "feature_rules/nonamespace.json");
    let found = with_code(document.diagnostics(), "feature_rules/identifier_namespace");
    assert_eq!(found.len(), 1, "{:#?}", document.diagnostics());
    // the game's content-log error, the rule kept: a kept error
    assert_eq!((found[0].severity, found[0].kept), (Severity::Error, true));
    assert_eq!(
        found[0].code.to_string(),
        "Feature rule identifier 'other' does not use the appropriate namespace syntax"
    );
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:feature_rules/description/identifier"
    );
}

#[test]
fn an_identifier_that_does_not_match_the_file_name_is_logged_and_the_rule_loads() {
    let document = identifier_fixture("a.json", "feature_rules/a.json");
    let found = with_code(document.diagnostics(), "feature_rules/identifier_mismatch");
    assert_eq!(found.len(), 1, "{:#?}", document.diagnostics());
    // the game's content-log error, the rule kept: a kept error
    assert_eq!((found[0].severity, found[0].kept), (Severity::Error, true));
    assert_eq!(
        found[0].code.to_string(),
        "Feature rule identifier 'b' does not match filename 'a'"
    );
}

#[test]
fn an_identifier_equal_to_the_file_stem_needs_no_namespace() {
    let document = identifier_fixture("plain.json", "feature_rules/plain.json");
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn an_empty_namespace_fails_the_syntax_check() {
    let text = rule("1.13.0", "surface_pass", None).replace("demo:test", ":test");
    let document = load_at("feature_rules/test.json", &text, &LoadContext::detached()).unwrap();
    assert!(has(document.diagnostics(), |c| c.id()
        == "feature_rules/identifier_namespace"
        && c.to_string()
            == "Feature rule identifier ':test' does not use the appropriate namespace syntax"));
}

#[test]
fn the_name_after_the_last_colon_is_compared_case_sensitively() {
    let text = rule("1.13.0", "surface_pass", None).replace("demo:test", "a:b:Test");
    let document = load_at("feature_rules/test.json", &text, &LoadContext::detached()).unwrap();
    assert!(has(document.diagnostics(), |c| c.id()
        == "feature_rules/identifier_mismatch"
        && c.to_string()
            == "Feature rule identifier 'Test' does not match filename 'test'"));
}

#[test]
fn the_name_is_compared_with_the_file_s_stem_in_a_sub_folder() {
    let text = rule("1.13.0", "surface_pass", None).replace("demo:test", "a:b:test");
    let document = load_at(
        "feature_rules/sub/test.json",
        &text,
        &LoadContext::detached(),
    )
    .unwrap();
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn a_minecraft_identifier_outside_the_base_game_is_not_refused() {
    let text = rule("1.13.0", "surface_pass", None).replace("demo:test", "minecraft:test");
    let document = load_at("feature_rules/test.json", &text, &LoadContext::detached()).unwrap();
    assert!(!has(document.diagnostics(), |c| c.kind() == Kind::InvalidValue));
}
