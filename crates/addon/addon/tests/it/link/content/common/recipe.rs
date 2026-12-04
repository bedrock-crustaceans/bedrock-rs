//! The world of a recipe: one behaviour pack with the recipe file, linked; and what a test
//! compares of the findings in the recipe file.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::{said_of, text};
use crate::link::common::stacks;

pub const FILE: &str = "recipes/demo.json";

/// The link findings of a world whose behaviour pack must load `recipes` recipes.
pub fn linked(
    recipes: usize,
    behavior: &[(&'static str, &str)],
    load: LoadOptions,
    options: LinkOptions,
) -> Diagnostics {
    let set = stacks(behavior, &[], load);
    let loaded = set.behavior.recipes();
    assert_eq!(
        loaded.len(),
        recipes,
        "{:#?}",
        loaded
            .diagnostics()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    set.link_with(&options)
}

pub fn link(behavior: &[(&'static str, &str)]) -> Diagnostics {
    let recipes = behavior
        .iter()
        .filter(|(path, _)| path.starts_with("recipes/"))
        .count();
    linked(
        recipes,
        behavior,
        LoadOptions::default(),
        LinkOptions::default(),
    )
}

/// A recipe file of `kind` (`shaped`, `furnace`) with the JSON `members` after its
/// description.
pub fn recipe(kind: &str, members: &str) -> String {
    format!(
        r#"{{"format_version": "1.12", "minecraft:recipe_{kind}": {{"description": {{"identifier": "demo:recipe"}}, {members}}}}}"#
    )
}

pub fn shaped(key: &str, result: &str) -> String {
    recipe(
        "shaped",
        &format!(
            r##""tags": ["crafting_table"], "pattern": ["#"], "key": {{"#": {key}}}, "result": {result}"##
        ),
    )
}

pub fn shapeless(ingredients: &str, result: &str) -> String {
    recipe(
        "shapeless",
        &format!(r#""tags": ["crafting_table"], "ingredients": {ingredients}, "result": {result}"#),
    )
}

/// What the findings in the recipe file say: the code, the severity, the JSON path, the
/// vanilla text and the reference (kind, name).
pub type Told = (
    &'static str,
    Severity,
    String,
    Option<String>,
    &'static str,
    String,
);

pub fn told_of(finding: &Diagnostic) -> Told {
    let said = said_of(finding);
    (said.0, said.1, said.3, text(finding), said.4, said.5)
}

pub fn told(found: &Diagnostics) -> Vec<Told> {
    found
        .iter()
        .filter(|finding| said_of(finding).2 == FILE)
        .map(told_of)
        .collect()
}

pub fn error(code: &'static str, path: &str, text: &str, kind: &'static str, id: &str) -> Told {
    (
        code,
        Severity::Error,
        path.to_owned(),
        Some(text.to_owned()),
        kind,
        id.to_owned(),
    )
}

pub const SHAPED: &str = "minecraft:recipe_shaped";
pub const SHAPELESS: &str = "minecraft:recipe_shapeless";
