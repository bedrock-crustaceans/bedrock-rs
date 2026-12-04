//! Ingredient `data` as Molang: read with the pack's version, compiled with the `molang`
//! feature, resolved to a number at load when it folds.

#![allow(dead_code, reason = "some helpers serve only the `molang` build")]

use crate::common::*;
use bedrock_addon_core::diagnostic::{Severity, codes};

use bedrock_addon_core::molang::{Molang, MolangList};
use bedrock_addon_family_recipe::Ingredient;
use bedrock_addon_family_recipe::IngredientObject;

fn object(ingredient: &Ingredient) -> &IngredientObject {
    match ingredient {
        Ingredient::Object(object) => object,
        Ingredient::Name(name) => panic!("not an object: {name}"),
    }
}

fn not_checked(
    document: &bedrock_addon_core::document::Document<bedrock_addon_family_recipe::Recipe>,
) -> u32 {
    document
        .diagnostics()
        .iter()
        .filter_map(|d| {
            // The family's count and core's are both the definition.
            let fields: u32 = d
                .code
                .args_of(&bedrock_addon_core::diagnostic::codes::MOLANG_NOT_CHECKED)?[0]
                .parse()
                .unwrap();
            assert_eq!(d.severity, Severity::Info);
            Some(fields)
        })
        .sum()
}

fn invalid_molang(
    document: &bedrock_addon_core::document::Document<bedrock_addon_family_recipe::Recipe>,
) -> Vec<&bedrock_addon_core::diagnostic::Diagnostic> {
    document
        .diagnostics()
        .iter()
        .filter(|d| matches!(d.code.id(), "core/invalid_molang"))
        .collect()
}

#[test]
fn an_ingredient_data_takes_the_packs_molang_version() {
    for cx in [cx_mev(1, 16, 0), cx_mev(1, 21, 100), cx()] {
        let document = loaded("data_molang.json", &with_check(cx.clone()));
        let data = object(&shaped(&document).key["#"]).data.as_ref().unwrap();
        let MolangList::One(Molang::Expr(source)) = data else {
            panic!("{data:?}");
        };
        assert_eq!(source.as_str(), "query.is_baby");
        assert_eq!(source.raw_version(), Some(cx.molang_version));
    }
}

#[cfg(feature = "molang")]
#[test]
fn data_in_each_molang_form_resolves_to_its_number() {
    let document = loaded("data_molang_forms.json", &cx_molang());
    silent(document.diagnostics());
    let key = &shaped(&document).key;
    assert_eq!([key["#"].aux(), key["$"].aux(), key["%"].aux()], [3, 1, 2]);
}

#[test]
fn without_the_compile_check_data_resolves_constants_only() {
    let document = loaded("data_molang_forms.json", &cx());
    let key = &shaped(&document).key;
    assert_eq!(
        [key["#"].aux(), key["$"].aux(), key["%"].aux()],
        [3, 1, 32767]
    );
}

#[test]
fn without_the_compile_check_one_data_expression_is_reported_as_not_checked() {
    let document = loaded("data_molang_forms.json", &cx());
    assert_eq!(not_checked(&document), 1);
}

/// The parser's line is level 3 and the recipe loads: a kept error.
#[cfg(feature = "molang")]
#[test]
fn an_unparsable_data_expression_is_one_kept_error() {
    let document = loaded("data_molang_unparsable.json", &cx_molang());
    let found = invalid_molang(&document);
    assert_eq!(found.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(found[0].severity, Severity::Error);
    assert!(found[0].kept);
}

#[cfg(feature = "molang")]
#[test]
fn an_unparsable_data_expression_carries_the_parsers_code_and_message() {
    let document = loaded("data_molang_unparsable.json", &cx_molang());
    let found = invalid_molang(&document);
    let Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(detail)) =
        found[0].detail.as_deref()
    else {
        panic!("{:#?}", found[0]);
    };
    assert_eq!(
        detail.code(),
        bedrock_addon_core::molang::DiagCode::StatementForm
    );
    assert_eq!(
        detail.message(),
        "Error: binary Add '+' operator at end of expression\n"
    );
}

#[cfg(feature = "molang")]
#[test]
fn an_unparsable_data_expression_reads_as_zero() {
    let document = loaded("data_molang_unparsable.json", &cx_molang());
    assert_eq!(shaped(&document).key["#"].aux(), 0);
}

/// The game evaluates `q.is_baby` with no actor to 0; evaluation needs molang's `vm`, which is
/// out of scope here: the expression compiles but is not evaluated.
#[cfg(feature = "molang")]
#[test]
fn a_query_in_data_compiles_without_a_finding() {
    let document = loaded("data_molang_query.json", &cx_molang());
    assert!(
        invalid_molang(&document).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    clean(document.diagnostics());
}

#[cfg(feature = "molang")]
#[test]
fn a_query_in_data_is_not_evaluated_and_data_stays_any() {
    let document = loaded("data_molang_query.json", &cx_molang());
    assert_eq!(not_checked(&document), 1);
    assert_eq!(shaped(&document).key["#"].aux(), 32767);
}

/// `ExpressionNode::parse` logs the line at level 3 (`_contentLog(true, 3, 22)`, then
/// `clear()`) and the recipe loads: a kept error.
#[test]
fn a_data_object_is_a_kept_error_naming_its_type() {
    let document = loaded("data_molang_object.json", &cx_molang());
    let finding = one(
        document.diagnostics(),
        "Type not convertible to Molang expression: {}",
        Severity::Error,
    );
    assert!(finding.kept);
    assert!(matches!(finding.code.id(), "recipe/data_not_molang"));
    assert_eq!(args(finding), ["7"]);
}

#[test]
fn a_data_object_reads_as_zero() {
    let document = loaded("data_molang_object.json", &cx_molang());
    assert_eq!(shaped(&document).key["#"].aux(), 0);
}

#[test]
fn a_data_object_is_kept_as_written() {
    let document = loaded("data_molang_object.json", &cx_molang());
    assert!(kept(&document, &["minecraft:recipe_shaped", "key", "#"], "data").is_some());
}

#[cfg(feature = "molang")]
#[test]
fn a_molang_that_compiles_in_an_old_pack_raises_no_finding_there() {
    let old = loaded("data_molang_version.json", &with_check(cx_mev(1, 16, 0)));
    assert!(invalid_molang(&old).is_empty(), "{:#?}", old.diagnostics());
}

#[cfg(feature = "molang")]
#[test]
fn a_molang_that_does_not_compile_in_a_new_pack_raises_kept_errors() {
    let new = loaded("data_molang_version.json", &with_check(cx_mev(1, 21, 100)));
    let found = invalid_molang(&new);
    assert!(!found.is_empty(), "{:#?}", new.diagnostics());
    assert!(
        found
            .iter()
            .all(|d| d.severity == Severity::Error && d.kept),
        "{found:#?}"
    );
    assert!(found.iter().any(|d| matches!(
        d.detail.as_deref(),
        Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(m))
            if m.code() == bedrock_addon_core::molang::DiagCode::StringMisuse
    )));
}

#[cfg(feature = "molang")]
#[test]
fn a_molang_that_does_not_compile_in_a_new_pack_reads_as_zero() {
    let new = loaded("data_molang_version.json", &with_check(cx_mev(1, 21, 100)));
    assert_eq!(shaped(&new).key["#"].aux(), 0);
}

/// Below Molang version 4 the game rejects an empty text without a line: ours is an
/// information.
#[cfg(feature = "molang")]
#[test]
fn an_empty_data_expression_is_a_rejected_expression_reported_as_an_information() {
    let document = loaded("data_molang_empty.json", &with_check(cx_mev(1, 16, 0)));
    let found = invalid_molang(&document);
    assert!(!found.is_empty(), "{:#?}", document.diagnostics());
    assert!(
        found.iter().all(|d| d.severity == Severity::Info),
        "{found:#?}"
    );
    assert!(found.iter().any(|d| matches!(
        d.detail.as_deref(),
        Some(bedrock_addon_core::diagnostic::DiagnosticDetail::Molang(m))
            if m.code() == bedrock_addon_core::molang::DiagCode::Syntax
    )));
}

#[cfg(feature = "molang")]
#[test]
fn an_empty_data_expression_reads_as_zero() {
    let document = loaded("data_molang_empty.json", &with_check(cx_mev(1, 16, 0)));
    assert_eq!(shaped(&document).key["#"].aux(), 0);
}

/// `data_value` is derived at load and not written: a hand-built ingredient equals its
/// re-parse, whatever its `data` evaluated to.
#[cfg(feature = "molang")]
#[test]
fn a_hand_built_data_expression_equals_its_reparse() {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::molang::MolangSource;
    use bedrock_addon_family_recipe::{Description, Output, Recipe, Shaped, Tags};

    let cx = cx_molang();
    let source = MolangSource::string("1 + 1", cx.molang_version.0);
    let ingredient = Ingredient::Object(IngredientObject {
        item: Some("minecraft:wool".to_owned()),
        data: Some(MolangList::One(Molang::Expr(source))),
        ..IngredientObject::default()
    });
    let recipe = Recipe::Shaped(Shaped {
        format_version: Some(bedrock_addon_core::version::FormatVersion::new(1, 12, 0)),
        description: Description {
            identifier: bedrock_addon_core::id::RecipeId::new("demo:wool").unwrap(),
        },
        tags: Some(Tags::One("crafting_table".to_owned())),
        pattern: vec!["#".to_owned()],
        key: [("#".to_owned(), ingredient)].into_iter().collect(),
        result: Output::One(Ingredient::Name("minecraft:torch".to_owned())),
        ..Shaped::default()
    });
    let document = parse_bytes("wool.json", recipe.to_json().unwrap().as_bytes(), &cx).unwrap();
    assert_eq!(shaped(&document).key["#"].aux(), 2);
    assert_eq!(document.value(), &recipe);
}

/// A list with an element that is no value: the game's line for it was not traced, so the
/// crate's note is an information; `data` reads 0.
#[test]
fn a_data_list_with_a_null_element_is_an_information() {
    let text = br##"{"format_version": "1.12", "minecraft:recipe_shaped": {"description": {"identifier": "demo:list"}, "tags": ["crafting_table"], "pattern": ["#"], "key": {"#": {"item": "minecraft:wool", "data": [1, null]}}, "result": {"item": "minecraft:torch"}}}"##;
    let document = parse_bytes("list.json", text, &cx_molang()).unwrap();
    let found: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| d.code.is(&codes::INVALID_TYPE))
        .collect();
    assert_eq!(found.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(found[0].severity, Severity::Info);
}

#[test]
fn a_data_list_with_a_null_element_reads_as_zero() {
    let text = br##"{"format_version": "1.12", "minecraft:recipe_shaped": {"description": {"identifier": "demo:list"}, "tags": ["crafting_table"], "pattern": ["#"], "key": {"#": {"item": "minecraft:wool", "data": [1, null]}}, "result": {"item": "minecraft:torch"}}}"##;
    let document = parse_bytes("list.json", text, &cx_molang()).unwrap();
    assert_eq!(shaped(&document).key["#"].aux(), 0);
}

/// The game has no line for a list: ours is an information.
#[test]
fn a_data_list_is_an_information_and_not_a_number() {
    let text = br##"{"format_version": "1.12", "minecraft:recipe_shaped": {"description": {"identifier": "demo:list"}, "tags": ["crafting_table"], "pattern": ["#"], "key": {"#": {"item": "minecraft:wool", "data": [1, "2"]}}, "result": {"item": "minecraft:torch"}}}"##;
    let document = parse_bytes("list.json", text, &cx_molang()).unwrap();
    let finding = document
        .diagnostics()
        .iter()
        .find(|d| d.code.is(&codes::INVALID_TYPE))
        .unwrap_or_else(|| panic!("{:#?}", document.diagnostics()));
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn a_data_list_is_read_as_a_list_with_any_aux() {
    let text = br##"{"format_version": "1.12", "minecraft:recipe_shaped": {"description": {"identifier": "demo:list"}, "tags": ["crafting_table"], "pattern": ["#"], "key": {"#": {"item": "minecraft:wool", "data": [1, "2"]}}, "result": {"item": "minecraft:torch"}}}"##;
    let document = parse_bytes("list.json", text, &cx_molang()).unwrap();
    let ingredient = &shaped(&document).key["#"];
    assert!(matches!(object(ingredient).data, Some(MolangList::Many(_))));
    assert_eq!(ingredient.aux(), 32767);
}
