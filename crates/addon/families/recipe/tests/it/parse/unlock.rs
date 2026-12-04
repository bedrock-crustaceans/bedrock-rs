//! The `unlock` member: its two shapes, what it defaults to and which recipe kinds read it.

use crate::common::*;
use bedrock_addon_core::document::{Document, Rejected};
use bedrock_addon_family_recipe::{Recipe, Unlock, UnlockContext};
use bedrock_addon_json::Object;

#[test]
fn a_1_12_recipe_without_unlock_is_always_unlocked_in_a_third_party_pack() {
    let document = loaded("shaped_1_12_no_unlock_thirdparty.json", &cx());
    clean(document.diagnostics());
    let requirement = document.unlock_requirement(false).unwrap();
    assert_eq!(requirement.context, UnlockContext::AlwaysUnlocked);
    assert!(requirement.ingredients.is_empty());
}

#[test]
fn a_1_12_recipe_without_unlock_has_context_none_in_a_base_game_pack() {
    let cx = cx_base_game();
    let document = loaded("shaped_1_12_no_unlock_basegame.json", &cx);
    clean(document.diagnostics());
    let requirement = document.unlock_requirement(cx.is_base_game_pack).unwrap();
    assert_eq!(requirement.context, UnlockContext::None);
}

#[test]
fn a_furnace_recipe_without_unlock_is_always_unlocked_at_1_20_10() {
    let document = loaded("furnace_no_unlock_1_20_10.json", &cx_base_game());
    clean(document.diagnostics());
    assert_eq!(
        document.unlock_requirement(true).unwrap().context,
        UnlockContext::AlwaysUnlocked
    );
}

#[test]
fn an_unlock_with_a_context_reads_the_context() {
    let document = loaded("shaped_1_20_10_unlock_context.json", &cx());
    clean(document.diagnostics());
    assert!(matches!(
        &shaped(&document).unlock,
        Some(Unlock::Context {
            context: UnlockContext::PlayerInWater,
            ..
        })
    ));
}

#[test]
fn an_unlock_with_an_ingredient_list_reads_the_ingredients() {
    let document = loaded("shaped_1_20_10_unlock_items.json", &cx());
    clean(document.diagnostics());
    let Some(Unlock::Ingredients(ingredients)) = &shaped(&document).unlock else {
        panic!("{:?}", shaped(&document).unlock);
    };
    assert_eq!(ingredients.len(), 1);
    assert_eq!(ingredients[0].item_name().unwrap().id(), "minecraft:stick");
}

#[test]
fn the_unlock_context_none_is_read_without_a_finding() {
    let document = loaded("shaped_1_20_10_unlock_context_none.json", &cx());
    silent(document.diagnostics());
    let requirement = document.unlock_requirement(false).unwrap();
    assert_eq!(requirement.context, UnlockContext::None);
}

#[test]
fn an_unlock_object_without_context_reads_as_always_unlocked_before_1_20() {
    let document = loaded("shaped_1_16_unlock_object_no_context.json", &cx());
    let requirement = document.unlock_requirement(false).unwrap();
    assert_eq!(requirement.context, UnlockContext::AlwaysUnlocked);
}

fn shaped_with_unlock(unlock: &str) -> Document<Recipe> {
    let text = shaped_with(&format!(r#"{PATTERN_KEY_RESULT}, "unlock": {unlock}"#));
    load_text(&text, &cx()).unwrap()
}

#[test]
fn an_unlock_that_is_a_string_reads_as_no_unlock() {
    let document = shaped_with_unlock(r#""AlwaysUnlocked""#);
    assert!(shaped(&document).unlock.is_none());
}

#[test]
fn an_unlock_that_is_a_string_is_kept_as_an_unknown_member() {
    let document = shaped_with_unlock(r#""AlwaysUnlocked""#);
    assert!(kept(&document, &["minecraft:recipe_shaped"], "unlock").is_some());
}

/// A furnace recipe at 1.20.10 with `unlock` as given.
fn furnace_with_unlock(unlock: &str) -> Result<Document<Recipe>, Rejected> {
    let text = payload(
        "furnace",
        &format!(
            r#""tags": ["furnace"], "input": "minecraft:beef", "output": "minecraft:cooked_beef", "unlock": {unlock}"#
        ),
    );
    load_text(&text, &cx())
}

#[test]
fn a_furnace_recipe_reads_its_unlock_context() {
    let document = furnace_with_unlock(r#"{"context": "PlayerHasManyItems"}"#).unwrap();
    assert_eq!(
        document.unlock_requirement(false).unwrap().context,
        UnlockContext::PlayerHasManyItems
    );
}

#[test]
fn a_furnace_unlock_without_members_is_always_unlocked_in_a_base_game_pack() {
    let document = furnace_with_unlock("{}").unwrap();
    assert_eq!(
        document.unlock_requirement(true).unwrap().context,
        UnlockContext::AlwaysUnlocked
    );
}

/// A brewing container recipe, a kind that does not read `unlock`, with one.
fn brewing_container_with_unlock() -> Document<Recipe> {
    let text = payload(
        "brewing_container",
        r#""tags": ["brewing_stand"], "input": "minecraft:potion", "reagent": "minecraft:gunpowder", "output": "minecraft:splash_potion", "unlock": {"context": "None"}"#,
    );
    load_text(&text, &cx()).unwrap()
}

#[test]
fn a_recipe_kind_that_does_not_read_unlock_has_no_unlock_requirement() {
    let document = brewing_container_with_unlock();
    assert!(matches!(document.value(), Recipe::BrewingContainer(_)));
    assert!(document.unlock_requirement(false).is_none());
}

#[test]
fn an_unlock_on_a_kind_that_does_not_read_it_is_kept_as_an_unknown_member() {
    let document = brewing_container_with_unlock();
    let unlock = kept(&document, &["minecraft:recipe_brewing_container"], "unlock");
    assert_eq!(unlock.and_then(|v| v.as_object()).map(Object::len), Some(1));
}
