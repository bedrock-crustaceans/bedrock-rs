//! The `format_version` of a recipe and the `min_engine_version` and base-game version of its
//! pack: what each gates.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{FormatVersion, MinEngineVersion};
use bedrock_addon_family_recipe::{Recipe, UnlockContext, input_count_allowed, unlock_required};

#[test]
fn a_recipe_without_a_format_version_is_a_kept_error() {
    // The game logs `Missing version tag` at level 3 (`_contentLog(true, 3, 25)`) and loads
    // the recipe as 1.0.0.
    let document = loaded("shaped_missing_format_version.json", &cx());
    let warnings: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| matches!(d.code.id(), "recipe/missing_version_tag"))
        .collect();
    assert_eq!(warnings.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(warnings[0].severity, Severity::Error);
    assert!(warnings[0].kept);
    assert_eq!(template(warnings[0]), Some("Missing version tag"));
}

#[test]
fn a_recipe_without_a_format_version_is_read_as_1_0_0() {
    let document = loaded("shaped_missing_format_version.json", &cx());
    assert_eq!(document.version().effective, FormatVersion::new(1, 0, 0));
    assert_eq!(document.version().written, None);
}

#[test]
fn a_recipe_without_a_format_version_is_always_unlocked() {
    let document = loaded("shaped_missing_format_version.json", &cx());
    assert_eq!(
        document.unlock_requirement(false).unwrap().context,
        UnlockContext::AlwaysUnlocked
    );
}

#[test]
fn a_format_version_above_the_engines_is_an_information_and_the_recipe_loads() {
    let document = loaded("shaped_format_version_99.json", &cx());
    let above: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|d| {
            d.code
                .args_of(&bedrock_addon_core::diagnostic::codes::FORMAT_VERSION_ABOVE_ENGINE)
                .is_some_and(|args| args[0] == "99.0.0")
        })
        .collect();
    assert_eq!(above.len(), 1, "{:#?}", document.diagnostics());
    assert_eq!(above[0].severity, Severity::Info);
    clean(document.diagnostics());
}

#[test]
fn a_format_version_array_reads_as_its_version() {
    let document = loaded("format_version_array.json", &cx());
    clean(document.diagnostics());
    assert_eq!(document.version().effective, FormatVersion::new(1, 20, 10));
    assert_eq!(
        document.format_version(),
        Some(FormatVersion::new(1, 20, 10))
    );
}

#[test]
fn a_format_version_that_is_a_number_or_a_two_part_array_reads_as_missing() {
    for name in [
        "format_version_array_two.json",
        "format_version_number.json",
    ] {
        let document = loaded(name, &cx());
        assert!(
            document
                .diagnostics()
                .iter()
                .any(|d| matches!(d.code.id(), "recipe/missing_version_tag")),
            "{name}: {:#?}",
            document.diagnostics()
        );
        assert_eq!(document.version().effective, FormatVersion::new(1, 0, 0));
    }
}

#[test]
fn a_1_20_10_recipe_without_unlock_is_refused_for_needing_unlock_data() {
    let rejected = rejected("shaped_1_20_10_no_unlock.json", &cx());
    let finding = one(&rejected.diagnostics, UNLOCK_REQUIRED, Severity::Error);
    assert!(matches!(finding.code.id(), "recipe/unlock_required"));
}

#[test]
fn a_1_26_30_recipe_without_unlock_is_refused_for_needing_unlock_data() {
    let rejected = rejected("shaped_1_26_30_no_unlock.json", &cx());
    one(&rejected.diagnostics, UNLOCK_REQUIRED, Severity::Error);
}

/// A copy of retail 1.26.45 `vanilla_1.26.30/recipes/sulfur.json`.
#[test]
fn a_1_26_30_recipe_loads_without_a_finding() {
    let document = loaded("shaped_1_26_30_sulfur.json", &cx_base_game());
    silent(document.diagnostics());
}

#[test]
fn a_1_26_30_recipe_reads_its_unlock_like_1_20_10() {
    let document = loaded("shaped_1_26_30_sulfur.json", &cx_base_game());
    let requirement = document.unlock_requirement(true).unwrap();
    assert_eq!(requirement.context, UnlockContext::None);
    assert_eq!(requirement.ingredients.len(), 1);
    assert_eq!(
        requirement.ingredients[0].item_name().unwrap().id(),
        "minecraft:sulfur_spike"
    );
}

#[test]
fn unlock_data_is_required_from_format_version_1_20_10() {
    assert!(!unlock_required(FormatVersion::new(1, 20, 0)));
    assert!(unlock_required(FormatVersion::new(1, 20, 10)));
    assert!(unlock_required(FormatVersion::new(1, 26, 30)));
}

#[test]
fn an_input_count_is_allowed_up_to_min_engine_version_1_19_22() {
    assert!(input_count_allowed(&MinEngineVersion::new(1, 19, 21)));
    assert!(input_count_allowed(&MinEngineVersion::new(1, 19, 22)));
    assert!(!input_count_allowed(&MinEngineVersion::new(1, 19, 23)));
}

#[test]
fn a_shaped_key_count_is_accepted_at_min_engine_version_1_19_20() {
    let document = loaded("shaped_key_count_mev_1_19_20.json", &cx_mev(1, 19, 20));
    clean(document.diagnostics());
    assert_eq!(shaped(&document).key["#"].count(), 2);
}

/// A pack without `min_engine_version` has the game's zeroed version, which is legacy.
#[test]
fn a_shaped_key_count_is_accepted_in_a_pack_without_min_engine_version() {
    let mut cx = cx();
    cx.min_engine_version = None;
    let document = loaded("shaped_key_count_mev_1_19_30.json", &cx);
    clean(document.diagnostics());
    assert_eq!(shaped(&document).key["#"].count(), 2);
}

#[test]
fn a_shaped_key_count_is_refused_at_min_engine_version_1_19_30() {
    let rejected = rejected("shaped_key_count_mev_1_19_30.json", &cx_mev(1, 19, 30));
    one(&rejected.diagnostics, NO_INPUT_COUNT, Severity::Error);
}

#[test]
fn a_refused_shaped_key_count_also_names_the_recipe_with_a_missing_ingredient() {
    let rejected = rejected("shaped_key_count_mev_1_19_30.json", &cx_mev(1, 19, 30));
    let site = one(
        &rejected.diagnostics,
        "Recipe for: {} is missing (unknown) ingredient",
        Severity::Error,
    );
    assert_eq!(args(site), ["demo:key_count"]);
}

#[test]
fn a_furnace_input_count_is_refused_at_every_min_engine_version() {
    for cx in [cx(), cx_mev(1, 19, 20), cx_mev(1, 16, 0)] {
        let rejected = rejected("furnace_input_count.json", &cx);
        one(&rejected.diagnostics, NO_INPUT_COUNT, Severity::Error);
        one(&rejected.diagnostics, RESULT_MALFORMED, Severity::Error);
    }
}

#[test]
fn a_brewing_mix_reagent_count_is_refused_even_in_a_legacy_pack() {
    let rejected = rejected("brewing_mix_reagent_count.json", &cx_mev(1, 19, 20));
    one(&rejected.diagnostics, NO_INPUT_COUNT, Severity::Error);
}

#[test]
fn a_brewing_mix_input_count_is_accepted_at_min_engine_version_1_19_20() {
    let document = loaded(
        "brewing_mix_input_count_mev_1_19_20.json",
        &cx_mev(1, 19, 20),
    );
    clean(document.diagnostics());
    let Recipe::BrewingMix(mix) = document.value() else {
        panic!()
    };
    assert_eq!(mix.input.count(), 2);
}

#[test]
fn a_brewing_mix_with_an_input_count_is_no_potion_mix() {
    let document = loaded(
        "brewing_mix_input_count_mev_1_19_20.json",
        &cx_mev(1, 19, 20),
    );
    let Recipe::BrewingMix(mix) = document.value() else {
        panic!()
    };
    assert!(mix.potion_mix().is_none());
}

/// The brewing mix logs only the ingredient's message, with no text for the recipe.
#[test]
fn a_brewing_mix_input_count_in_a_modern_pack_is_refused_with_one_error() {
    for cx in [cx_mev(1, 19, 30), cx()] {
        let rejected = rejected("brewing_mix_input_count_mev_1_19_20.json", &cx);
        one(&rejected.diagnostics, NO_INPUT_COUNT, Severity::Error);
        assert_eq!(
            rejected.diagnostics.at_least(Severity::Error).count(),
            1,
            "{:#?}",
            rejected.diagnostics
        );
    }
}

#[test]
fn a_smithing_trim_is_refused_in_a_world_before_1_20() {
    let rejected = rejected("smithing_trim_prec_1_20_world.json", &cx_world(1, 19));
    let finding = one(
        &rejected.diagnostics,
        "Smithing Trim Recipe: {} is invalid. Smithing Trim Recipes are only supported from version 1.20 onwards.",
        Severity::Error,
    );
    assert_eq!(args(finding), ["minecraft:smithing_armor_trim"]);
}

#[test]
fn a_smithing_trim_loads_in_a_world_from_1_20() {
    let document = loaded("smithing_trim_prec_1_20_world.json", &cx_world(1, 20));
    silent(document.diagnostics());
}

/// `TRANSFORM` with the template member replaced by `template` (none when empty).
fn smithing_transform_with_template(template: &str) -> Vec<u8> {
    let members = if template.is_empty() {
        TRANSFORM.replace(
            r#""template": "minecraft:netherite_upgrade_smithing_template", "#,
            "",
        )
    } else {
        TRANSFORM.replace(
            r#""template": "minecraft:netherite_upgrade_smithing_template""#,
            &format!(r#""template": {template}"#),
        )
    };
    payload("smithing_transform", &members)
}

#[test]
fn a_smithing_transform_template_is_optional() {
    let document = load_text(&smithing_transform_with_template(""), &cx()).unwrap();
    let Recipe::SmithingTransform(recipe) = document.value() else {
        panic!()
    };
    assert!(recipe.template.is_none());
}

#[test]
fn a_smithing_transform_template_is_not_read_in_a_world_before_1_20() {
    // so even a bad one passes
    let text = smithing_transform_with_template(r#"{"tag": "x"}"#);
    let document = load_text(&text, &cx_world(1, 19)).unwrap();
    let Recipe::SmithingTransform(recipe) = document.value() else {
        panic!()
    };
    assert!(recipe.template.is_none());
    assert!(!document.diagnostics().has_errors());
}

#[test]
fn an_unread_smithing_transform_template_is_kept_for_write_back() {
    let text = smithing_transform_with_template(r#"{"tag": "x"}"#);
    let document = load_text(&text, &cx_world(1, 19)).unwrap();
    assert!(
        kept(
            &document,
            &["minecraft:recipe_smithing_transform"],
            "template"
        )
        .is_some()
    );
}
