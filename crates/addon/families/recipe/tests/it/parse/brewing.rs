//! Brewing recipes.

use crate::common::*;
use bedrock_addon_family_recipe::{PotionMix, Recipe};

#[test]
fn a_brewing_mix_with_a_potion_type_reads_as_a_potion_mix() {
    let document = loaded("brewing_mix_potion_type.json", &cx_base_game());
    clean(document.diagnostics());
    let Recipe::BrewingMix(mix) = document.value() else {
        panic!()
    };
    let potions = mix.potion_mix().unwrap();
    assert_eq!(potions.input, "minecraft:awkward");
    assert_eq!(potions.output, "minecraft:weakness");
}

#[test]
fn a_potion_mix_is_made_for_each_of_the_three_containers() {
    assert_eq!(PotionMix::CONTAINERS.len(), 3);
}
