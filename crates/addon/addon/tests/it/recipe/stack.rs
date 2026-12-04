//! `bp.recipes()`: which recipe a pack stack holds, what shadows what, and the walk over them.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::recipe::{Recipe, RecipeNamespace};
use bedrock_addon::id::RecipeId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, Pack, PackOrigin, PackStack};

use super::common::*;
use super::packs::*;

const MEV: [u16; 3] = [1, 21, 0];

fn fixture_pack(n: u128, dir: &str) -> Pack {
    pack(n, MEV, PackOrigin::Unknown, files_below(dir))
}

/// A stack of `packs`, top first.
fn stack(packs: Vec<Pack>) -> PackStack<Behavior> {
    PackStack::<Behavior>::of(packs, LoadOptions::default()).unwrap()
}

fn id(text: &str) -> RecipeId {
    RecipeId::new(text).unwrap()
}

/// A stack of the one pack holding two files with the identifier `demo:twice`.
fn same_pack_duplicate() -> PackStack<Behavior> {
    stack(vec![fixture_pack(1, "same_pack_duplicate")])
}

#[test]
fn a_duplicate_identifier_in_one_pack_keeps_the_first_file() {
    let stack = same_pack_duplicate();
    let recipes = stack.recipes();
    // `a.json` (shaped) loads; `b.json` (furnace, another namespace) is still a duplicate
    let first = recipes
        .get(RecipeNamespace::Crafting, &id("demo:twice"))
        .unwrap();
    assert_eq!(first.origin().path.as_str(), "recipes/a.json");
    assert!(
        recipes
            .get(RecipeNamespace::Furnace, &id("demo:twice"))
            .is_none()
    );
}

#[test]
fn a_duplicate_identifier_in_one_pack_rejects_the_second_file() {
    let stack = same_pack_duplicate();
    let rejected: Vec<_> = stack.recipes().rejected().collect();
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0].origin.path.as_str(), "recipes/b.json");
}

#[test]
fn the_rejected_duplicate_carries_the_duplicate_identifier_finding() {
    let stack = same_pack_duplicate();
    let rejected: Vec<_> = stack.recipes().rejected().collect();
    let finding = one(
        &rejected[0].diagnostics,
        "JSON: {} has duplicate identifier in same pack: {}",
        Severity::Error,
    );
    assert!(finding.is(&bedrock_addon::families::recipe::codes::DUPLICATE_IDENTIFIER));
    assert_eq!(args(finding), ["recipes/b.json", "demo:twice"]);
}

/// The top pack and the bottom pack of the override fixture, both holding `x:y`.
fn stack_override() -> PackStack<Behavior> {
    stack(vec![
        fixture_pack(1, "stack_override/top"),
        fixture_pack(2, "stack_override/bottom"),
    ])
}

#[test]
fn the_top_packs_recipe_wins() {
    let stack = stack_override();
    let effective = stack
        .recipes()
        .get(RecipeNamespace::Crafting, &id("x:y"))
        .unwrap();
    assert_eq!(effective.origin().pack.index(), Some(0));
    let Recipe::Shaped(shaped) = effective.value() else {
        panic!()
    };
    assert_eq!(shaped.result.as_slice()[0].count(), 8);
}

#[test]
fn the_shadowed_recipe_is_not_a_finding() {
    let stack = stack_override();
    let recipes = stack.recipes();
    assert_eq!(recipes.rejected().count(), 0);
    assert!(
        recipes.diagnostics().next().is_none(),
        "{:#?}",
        recipes.diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn a_shapeless_recipe_on_top_shadows_a_shaped_one_with_the_same_identifier() {
    let stack = stack(vec![
        fixture_pack(1, "stack_override_cross_type/top"),
        fixture_pack(2, "stack_override_cross_type/bottom"),
    ]);
    let recipes = stack.recipes();
    let effective = recipes.get(RecipeNamespace::Crafting, &id("x:y")).unwrap();
    assert!(matches!(effective.value(), Recipe::Shapeless(_)));
    assert_eq!(recipes.len(), 1);
}

/// A furnace recipe on top and a crafting recipe below, both `x:y`.
fn other_type_override() -> PackStack<Behavior> {
    stack(vec![
        fixture_pack(1, "stack_override_other_type/top"),
        fixture_pack(2, "stack_override_other_type/bottom"),
    ])
}

#[test]
fn recipes_of_another_namespace_with_the_same_identifier_both_load() {
    let stack = other_type_override();
    let recipes = stack.recipes();
    assert!(recipes.get(RecipeNamespace::Furnace, &id("x:y")).is_some());
    assert!(recipes.get(RecipeNamespace::Crafting, &id("x:y")).is_some());
    assert_eq!(recipes.len(), 2);
}

#[test]
fn a_borrowed_recipes_iterates_every_effective_recipe_in_namespace_order() {
    let stack = other_type_override();
    let recipes = stack.recipes();
    let mut walked = 0;
    for (recipe_id, _document) in recipes {
        assert_eq!(recipe_id, &id("x:y"));
        walked += 1;
    }
    assert_eq!(walked, recipes.len());
    assert_eq!(recipes.into_iter().count(), recipes.iter().count());
}

/// A top recipe that fails to load and a good one below it.
fn failed_top() -> PackStack<Behavior> {
    stack(vec![
        fixture_pack(1, "stack_override_failed_top/top"),
        fixture_pack(2, "stack_override_failed_top/bottom"),
    ])
}

#[test]
fn a_top_recipe_that_fails_to_load_lets_the_lower_recipe_load() {
    let stack = failed_top();
    let effective = stack
        .recipes()
        .get(RecipeNamespace::Crafting, &id("x:y"))
        .unwrap();
    assert_eq!(effective.origin().pack.index(), Some(1));
}

#[test]
fn a_top_recipe_that_fails_to_load_is_rejected() {
    let stack = failed_top();
    let rejected: Vec<_> = stack.recipes().rejected().collect();
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0].origin.pack.index(), Some(0));
}

/// A top recipe without tags, registering nothing, over a good one.
fn tags_missing_override() -> PackStack<Behavior> {
    stack(vec![
        fixture_pack(1, "tags_missing_override/top"),
        fixture_pack(2, "tags_missing_override/bottom"),
    ])
}

/// The top recipe registers nothing (it has no tag), and the one below it is still skipped.
#[test]
fn a_top_recipe_without_tags_still_reserves_its_identifier() {
    let stack = tags_missing_override();
    let effective = stack
        .recipes()
        .get(RecipeNamespace::Crafting, &id("x:y"))
        .unwrap();
    assert_eq!(effective.origin().pack.index(), Some(0));
    assert!(effective.tags().is_empty());
}

#[test]
fn a_top_recipe_without_tags_keeps_its_no_tags_error() {
    let stack = tags_missing_override();
    let effective = stack
        .recipes()
        .get(RecipeNamespace::Crafting, &id("x:y"))
        .unwrap();
    one_kept(effective.diagnostics(), "No tags specified");
}

#[test]
fn only_files_with_the_exact_json_extension_are_read() {
    let stack = stack(vec![fixture_pack(1, "extension")]);
    let recipes = stack.recipes();
    assert_eq!(recipes.len(), 1);
    assert!(
        recipes
            .get(RecipeNamespace::Crafting, &id("demo:lower_case_extension"))
            .is_some()
    );
    assert_eq!(recipes.rejected().count(), 0);
    assert!(recipes.diagnostics().next().is_none());
}

#[test]
fn a_base_game_pack_gets_the_base_game_unlock_default() {
    let files = vec![(
        "recipes/basegame.json".to_owned(),
        fixture("shaped_1_12_no_unlock_basegame.json"),
    )];
    let stack = stack(vec![pack(1, MEV, PackOrigin::Package, files)]);
    let recipes = stack.recipes();
    let recipe = recipes
        .get(RecipeNamespace::Crafting, &id("demo:basegame"))
        .unwrap();
    // a `Package` pack is a base-game pack
    assert_eq!(
        recipe.unlock_requirement(true).unwrap().context,
        bedrock_addon::families::recipe::UnlockContext::None
    );
}

/// The recipe `shaped_key_count_mev_1_19_20.json` in a pack with `min_engine_version` `mev`.
fn key_count_stack(mev: [u16; 3]) -> PackStack<Behavior> {
    let files = vec![(
        "recipes/legacy.json".to_owned(),
        fixture("shaped_key_count_mev_1_19_20.json"),
    )];
    stack(vec![pack(1, mev, PackOrigin::Unknown, files)])
}

#[test]
fn a_legacy_packs_min_engine_version_lets_a_key_count_load() {
    assert_eq!(key_count_stack([1, 19, 20]).recipes().len(), 1);
}

#[test]
fn a_modern_packs_min_engine_version_rejects_a_key_count() {
    let modern = key_count_stack([1, 19, 30]);
    assert_eq!(modern.recipes().len(), 0);
    assert_eq!(modern.recipes().rejected().count(), 1);
}

#[test]
fn subfolders_of_recipes_are_read() {
    let files = vec![(
        "recipes/sub/deep.json".to_owned(),
        fixture("shaped_1_12_no_unlock_thirdparty.json"),
    )];
    let stack = stack(vec![pack(1, MEV, PackOrigin::Unknown, files)]);
    assert_eq!(stack.recipes().len(), 1);
}

#[test]
fn the_accessor_caches_the_collection() {
    let stack = stack(vec![fixture_pack(1, "stack_override/top")]);
    assert!(std::ptr::eq(stack.recipes(), stack.recipes()));
}

#[test]
fn a_stack_of_one_recipe_is_not_empty_and_iterates_it_once() {
    let stack = stack(vec![fixture_pack(1, "stack_override/top")]);
    assert_eq!(stack.recipes().iter().count(), 1);
    assert!(!stack.recipes().is_empty());
}
