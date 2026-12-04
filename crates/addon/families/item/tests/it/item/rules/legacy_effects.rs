//! The effects of a legacy food, looked up in the effects the host provides.

use crate::item::common::*;

/// A host whose provider knows no effect: a legacy food effect the game's tables know is then
/// told as a name no effect has, the effect kept, as for any unknown name.
struct NoEffects;

impl bedrock_addon_core::load::BuiltIns for NoEffects {
    fn contains(&self, _kind: &'static str, _id: &str) -> bool {
        false
    }
    fn effect(&self, _name: &str) -> bool {
        false
    }
}

/// A legacy food that names an effect and a removed effect.
fn food_with_effects() -> String {
    item(
        "1.10",
        "minecraft:x",
        r#""minecraft:food": {"nutrition": 1, "effects": [{"name": "speed"}], "remove_effects": ["poison"]}"#,
    )
}

#[test]
fn the_legacy_effects_the_game_s_tables_know_say_nothing() {
    let tables = findings(&food_with_effects(), &allowlisted());
    assert!(!has_code(&tables, "item/legacy_effect_name"), "{tables:#?}");
    assert!(!has_text(&tables, "Failed to load"), "{tables:#?}");
}

/// Under a host that knows no effect, the effects of the food are told by name.
#[test]
fn a_legacy_effect_the_provider_does_not_know_is_told() {
    let mut hosted = allowlisted();
    hosted.set_built_ins(Some(std::sync::Arc::new(NoEffects)));
    let told = findings(&food_with_effects(), &hosted);
    finding(
        &told,
        "item/legacy_effect_name",
        "minecraft:item/components/minecraft:food/effects/0",
        "Item[minecraft:x] Failed to load effect with name[speed] from Json. bad name?",
    );
    finding(
        &told,
        "item/legacy_effect_name",
        "minecraft:item/components/minecraft:food/remove_effects/0",
        "Item[minecraft:x] Failed to load remove_effect with name[poison] from Json. bad name?",
    );
}
