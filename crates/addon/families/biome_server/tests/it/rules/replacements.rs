//! The rules on `minecraft:replace_biomes`: its list, its dimensions and its pairs.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_biome_server::component::ReplaceBiomes;

use super::super::common::{biome, context, has, loads, rejected, replacing};

const EMPTY: &str = r#""minecraft:replace_biomes": {"replacements": []}"#;

/// The 1.21.x constraint's text for an empty list.
#[test]
fn an_empty_replacement_list_is_refused_below_1_26_0() {
    assert!(has(
        &rejected(&biome("1.21.120", "test:x", EMPTY), &context()),
        |c| matches!(c.id(), "biome_server/empty_replacements_1_21_80"),
        Severity::Error,
        "expected array with at least 1 element"
    ));
}

/// The 1.26.0 constraint's text for an empty list.
#[test]
fn an_empty_replacement_list_is_refused_from_1_26_0() {
    assert!(has(
        &rejected(&biome("1.26.0", "test:replacer", EMPTY), &context()),
        |c| matches!(c.id(), "biome_server/empty_replacements_1_26_0"),
        Severity::Error,
        "Expected array with at least 1 element"
    ));
}

#[test]
fn a_repeated_dimension_and_target_pair_is_refused() {
    let repeated = biome(
        "1.26.0",
        "test:replacer",
        r#""minecraft:replace_biomes": {"replacements": [
            {"dimension": "minecraft:overworld", "targets": ["plains"], "amount": 0.5, "noise_frequency_scale": 1.0},
            {"dimension": "minecraft:overworld", "targets": ["plains"], "amount": 0.5, "noise_frequency_scale": 1.0}
        ]}"#,
    );
    assert!(has(
        &rejected(&repeated, &context()),
        |c| matches!(c.id(), "biome_server/duplicate_pair"),
        Severity::Error,
        "Dimension and target biome pairing already defined: 'minecraft:overworld', 'plains'"
    ));
}

/// The Nether is a replacement dimension from 1.26.0 on.
#[test]
fn the_nether_is_a_replacement_dimension_from_1_26_0() {
    let found = rejected(&replacing("1.21.120", "minecraft:nether", ""), &context());
    assert!(
        has(
            &found,
            |c| matches!(c.id(), "biome_server/dimension_1_21_80"),
            Severity::Error,
            "Dimension must be 'minecraft:overworld' but is 'minecraft:nether'"
        ),
        "{found:#?}"
    );
    let loaded = loads(&replacing("1.26.0", "minecraft:nether", ""), &context());
    assert!(loaded.components.contains::<ReplaceBiomes>());
}

/// From 1.26.0 the End is still no replacement dimension.
#[test]
fn the_end_is_no_replacement_dimension_at_1_26_0() {
    assert!(has(
        &rejected(&replacing("1.26.0", "minecraft:the_end", ""), &context()),
        |c| matches!(c.id(), "biome_server/dimension_1_26_0"),
        Severity::Error,
        "Dimension must be either 'minecraft:overworld' or 'minecraft:nether' but is 'minecraft:the_end'"
    ));
}

/// Replacements in two dimensions are a warning.
#[test]
fn replacements_in_two_dimensions_are_a_warning() {
    let both = biome(
        "1.26.0",
        "test:x",
        r#""minecraft:replace_biomes": {"replacements": [
            {"dimension": "minecraft:overworld", "targets": ["plains"], "amount": 0.5, "noise_frequency_scale": 1.0},
            {"dimension": "minecraft:nether", "targets": ["crimson_forest"], "amount": 0.5, "noise_frequency_scale": 1.0}
        ]}"#,
    );
    let document = loads(&both, &context());
    assert!(has(
        document.diagnostics(),
        |c| matches!(c.id(), "biome_server/multiple_dimensions"),
        Severity::Warning,
        "Replacement present in multiple Dimensions"
    ));
}
