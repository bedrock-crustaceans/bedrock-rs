//! The findings of a shaped recipe: its pattern, its key and its result.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn a_pattern_four_symbols_wide_is_not_added() {
    let rejected = rejected("shaped_pattern_4_wide.json", &cx());
    let finding = one(
        &rejected.diagnostics,
        "Adding a recipe larger than 3x3: {} width, {} height",
        Severity::Error,
    );
    assert_eq!(args(finding), ["4", "1"]);
}

#[test]
fn a_pattern_four_rows_tall_is_not_added() {
    let text = br##"{"format_version": "1.12", "minecraft:recipe_shaped": {"description": {"identifier": "demo:tall"}, "tags": ["crafting_table"], "pattern": ["#", "#", "#", "#"], "key": {"#": "minecraft:stick"}, "result": "minecraft:torch"}}"##;
    let rejected = parse_bytes("tall.json", text, &cx()).unwrap_err();
    let finding = one(
        &rejected.diagnostics,
        "Adding a recipe larger than 3x3: {} width, {} height",
        Severity::Error,
    );
    assert_eq!(args(finding), ["1", "4"]);
}

#[test]
fn a_result_list_with_one_bad_entry_is_a_malformed_result() {
    let rejected = rejected("shaped_result_array_one_bad.json", &cx());
    one(&rejected.diagnostics, RESULT_MALFORMED, Severity::Error);
}

/// The game drops these silently, so the finding carries no text of the game's.
#[test]
fn a_missing_empty_or_mistyped_pattern_or_key_drops_the_recipe_at_that_member() {
    const KEY: &str = r##""key": {"#": "minecraft:stick"}"##;
    const RESULT: &str = r#""result": "minecraft:torch""#;
    let cases = [
        (
            format!("{KEY}, {RESULT}"),
            "core/missing_required_field",
            "pattern",
        ),
        (
            format!(r#""pattern": [], {KEY}, {RESULT}"#),
            "core/invalid_value",
            "pattern",
        ),
        (
            format!(r##""pattern": "#", {KEY}, {RESULT}"##),
            "core/invalid_type",
            "pattern",
        ),
        (
            format!(r#""pattern": [1], {KEY}, {RESULT}"#),
            "core/invalid_type",
            "pattern/0",
        ),
        (
            format!(r##""pattern": ["#"], {RESULT}"##),
            "core/missing_required_field",
            "key",
        ),
        (
            format!(r##""pattern": ["#"], "key": {{}}, {RESULT}"##),
            "core/invalid_value",
            "key",
        ),
        (
            format!(r##""pattern": ["#"], "key": ["minecraft:stick"], {RESULT}"##),
            "core/invalid_type",
            "key",
        ),
        (
            format!(r##""pattern": ["#"], "key": {{"": "minecraft:stick"}}, {RESULT}"##),
            "core/invalid_value",
            "key/",
        ),
    ];
    for (members, code, member) in cases {
        let diagnostics = rejects(&shaped_with(&members), &cx());
        let errors: Vec<_> = diagnostics.at_least(Severity::Error).collect();
        assert_eq!(errors.len(), 1, "{members}: {errors:#?}");
        assert_eq!(errors[0].code.id(), code, "{members}");
        assert_eq!(
            errors[0].location.json_path.to_string(),
            format!("minecraft:recipe_shaped/{member}"),
            "{members}"
        );
        assert!(template(errors[0]).is_none(), "{members}: {errors:#?}");
    }
}

/// A shaped recipe whose pattern is `pattern` and whose key and result are fine.
fn with_pattern(pattern: &str) -> bedrock_addon_core::diagnostic::Diagnostics {
    rejects(
        &shaped_with(&format!(
            r##""pattern": {pattern}, "key": {{"#": "minecraft:stick"}}, "result": "minecraft:torch""##
        )),
        &cx(),
    )
}

#[test]
fn a_pattern_with_no_keyed_symbol_is_not_added_and_names_the_recipe() {
    let diagnostics = with_pattern(r#"["ab"]"#);
    let finding = one(
        &diagnostics,
        "Recipes::addShapedRecipe: '{}' doesn't have a single valid key in its pattern!",
        Severity::Error,
    );
    assert_eq!(args(finding), ["demo:r"]);
}

#[test]
fn a_pattern_of_only_spaces_is_an_empty_recipe() {
    let diagnostics = with_pattern(r#"["  "]"#);
    one(
        &diagnostics,
        "Recipes::addShapedRecipe: adding an empty recipe!",
        Severity::Error,
    );
}

#[test]
fn an_empty_result_list_has_no_result_items() {
    let diagnostics = rejects(
        &shaped_with(r##""pattern": ["#"], "key": {"#": "minecraft:stick"}, "result": []"##),
        &cx(),
    );
    one(
        &diagnostics,
        "Recipe has no result item(s)",
        Severity::Error,
    );
}

#[test]
fn a_missing_result_is_a_malformed_result() {
    let diagnostics = rejects(
        &shaped_with(r##""pattern": ["#"], "key": {"#": "minecraft:stick"}"##),
        &cx(),
    );
    one(&diagnostics, "Recipe result malformed", Severity::Error);
}
