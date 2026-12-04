//! The constraints on members: ranges and lengths, and the checks of the game's glue between
//! the read and the component (pairs, ordered bounds, entries of a weighted list).

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::diagnostic::codes;

use super::super::common::{CAPPED, biome, context, errors, load, loads, rejected};

/// The texts of the errors.
fn error_texts(found: &Diagnostics) -> Vec<String> {
    errors(found).iter().map(|d| d.code.to_string()).collect()
}

/// The one error a 1.21.110 biome of `components` is refused with: its text and its path below
/// `components`.
#[track_caller]
fn glue_error(components: &str, text: &str, at: &str) {
    let found = rejected(&biome("1.21.110", "test:glue", components), &context());
    let errors = errors(&found);
    assert_eq!(errors.len(), 1, "{found:#?}");
    assert_eq!(errors[0].code.to_string(), text);
    assert_eq!(
        errors[0].location.json_path.to_string(),
        format!("minecraft:biome/components/{at}")
    );
}

/// Both height forms.
#[test]
fn a_noise_type_beside_noise_params_is_refused() {
    glue_error(
        r#""minecraft:overworld_height": {"noise_type": "default", "noise_params": [0.1, 0.2]}"#,
        "Cannot specify both noise_type and noise_params",
        "minecraft:overworld_height",
    );
}

#[test]
fn a_reversed_snow_accumulation_is_refused() {
    glue_error(
        r#""minecraft:climate": {"snow_accumulation": [0.5, 0.25]}"#,
        "Incorrect values for snow_accumulation - first element (minimum) cannot be larger than second element (maximum)",
        "minecraft:climate/snow_accumulation",
    );
}

#[test]
fn an_empty_noise_range_is_refused() {
    glue_error(
        r#""minecraft:surface_material_adjustments": {"adjustments": [{"materials": {"top_material": "minecraft:sand"}, "noise_range": [0.5, 0.5]}]}"#,
        "Incorrect values for noise_range bounds - upper bound (second value) should be strictly greater than lower bound (first value)",
        "minecraft:surface_material_adjustments/adjustments/0/noise_range",
    );
}

/// The member constraints: each value just outside its range or length is refused at its
/// member, and the bounds themselves pass.
#[test]
fn a_member_outside_its_constraint_is_refused_at_the_member() {
    let overworld = |depth: i32| {
        format!(
            r#""minecraft:surface_builder": {{"builder": {{"type": "minecraft:overworld", "sea_floor_depth": {depth}, "sea_floor_material": "minecraft:gravel", "foundation_material": "minecraft:stone", "mid_material": "minecraft:dirt", "top_material": "minecraft:grass_block", "sea_material": "minecraft:water"}}}}"#
        )
    };
    let swamp = |puddles: i32| {
        format!(
            r#""minecraft:surface_builder": {{"builder": {{"type": "minecraft:swamp", "sea_floor_depth": 7, "sea_floor_material": "minecraft:gravel", "foundation_material": "minecraft:stone", "mid_material": "minecraft:dirt", "top_material": "minecraft:grass_block", "sea_material": "minecraft:water", "max_puddle_depth_below_sea_level": {puddles}}}}}"#
        )
    };
    let replacement = |targets: &str, amount: f32, scale: f32| {
        format!(
            r#""minecraft:replace_biomes": {{"replacements": [{{"dimension": "minecraft:overworld", "targets": {targets}, "amount": {amount}, "noise_frequency_scale": {scale}}}]}}"#
        )
    };
    let amplitudes = |n: usize| {
        let list = vec!["1.0"; n].join(", ");
        format!(
            r#""minecraft:surface_builder": {{"builder": {{"type": "minecraft:noise_gradient", "noise_descriptor": {{"name": "test:n", "first_octave": 0, "amplitudes": [{list}]}}, "noise_block_specifiers": [{{"block": "minecraft:stone"}}]}}}}"#
        )
    };
    let cases: Vec<(String, &str)> = vec![
        (
            r#""minecraft:creature_spawn_probability": {"probability": 0.8}"#.to_owned(),
            "minecraft:creature_spawn_probability/probability",
        ),
        (
            overworld(128),
            "minecraft:surface_builder/builder/sea_floor_depth",
        ),
        (
            overworld(-1),
            "minecraft:surface_builder/builder/sea_floor_depth",
        ),
        (
            swamp(128),
            "minecraft:surface_builder/builder/max_puddle_depth_below_sea_level",
        ),
        (
            CAPPED.replace(
                r#""floor_materials": ["minecraft:netherrack"]"#,
                r#""floor_materials": []"#,
            ),
            "minecraft:surface_builder/builder/floor_materials",
        ),
        (
            replacement("[]", 0.5, 1.0),
            "minecraft:replace_biomes/replacements/0/targets",
        ),
        (
            replacement(r#"["plains"]"#, 1.5, 1.0),
            "minecraft:replace_biomes/replacements/0/amount",
        ),
        (
            replacement(r#"["plains"]"#, 0.5, 0.0),
            "minecraft:replace_biomes/replacements/0/noise_frequency_scale",
        ),
        (
            replacement(r#"["plains"]"#, 0.5, 101.0),
            "minecraft:replace_biomes/replacements/0/noise_frequency_scale",
        ),
        (
            amplitudes(0),
            "minecraft:surface_builder/builder/noise_descriptor/amplitudes",
        ),
        (
            amplitudes(101),
            "minecraft:surface_builder/builder/noise_descriptor/amplitudes",
        ),
    ];
    for (components, at) in cases {
        let components = if components.starts_with('{') {
            format!(r#""minecraft:surface_builder": {{"builder": {components}}}"#)
        } else {
            components
        };
        let found = rejected(&biome("1.26.30", "test:x", &components), &context());
        let errors_found = errors(&found);
        assert_eq!(errors_found.len(), 1, "{at}: {found:#?}");
        assert!(errors_found[0].code.is(&codes::INVALID_VALUE));
        assert_eq!(
            errors_found[0].location.json_path.to_string(),
            format!("minecraft:biome/components/{at}"),
        );
    }
    // The bounds themselves pass.
    loads(&biome("1.26.30", "test:x", &overworld(127)), &context());
    loads(&biome("1.26.30", "test:x", &swamp(0)), &context());
    loads(&biome("1.26.30", "test:x", &amplitudes(100)), &context());
}

/// The path of the one `InvalidValue` constraint error `text` is rejected with, or `None`
/// when it loads.
fn constraint_at(text: &str) -> Option<String> {
    let found = match load(text, &context()) {
        Ok(_) => return None,
        Err(rejected) => rejected.diagnostics,
    };
    let errors_found = errors(&found);
    assert_eq!(errors_found.len(), 1, "{found:#?}");
    assert!(errors_found[0].code.is(&codes::INVALID_VALUE));
    Some(errors_found[0].location.json_path.to_string())
}

/// The ends of each range: `probability` in `[0, 0.75]`, `amount` in `(0, 1]`,
/// `noise_frequency_scale` in `(0, 100]`, `ceiling_materials` at least one element.
#[test]
fn each_member_range_ends_where_the_game_puts_it() {
    let probability = |p: &str| {
        biome(
            "1.26.30",
            "test:x",
            &format!(r#""minecraft:creature_spawn_probability": {{"probability": {p}}}"#),
        )
    };
    let at = "minecraft:biome/components/minecraft:creature_spawn_probability/probability";
    for p in ["0.0", "0.75"] {
        assert_eq!(constraint_at(&probability(p)), None, "probability {p}");
    }
    for p in ["-0.1", "-1.0", "-0.000001", "0.7500001", "1.0"] {
        assert_eq!(
            constraint_at(&probability(p)).as_deref(),
            Some(at),
            "probability {p}"
        );
    }
    let replacement = |amount: &str, scale: &str| {
        biome(
            "1.26.0",
            "test:x",
            &format!(
                r#""minecraft:replace_biomes": {{"replacements": [{{"dimension": "minecraft:overworld", "targets": ["plains"], "amount": {amount}, "noise_frequency_scale": {scale}}}]}}"#
            ),
        )
    };
    let member =
        |m: &str| format!("minecraft:biome/components/minecraft:replace_biomes/replacements/0/{m}");
    assert_eq!(constraint_at(&replacement("1.0", "100.0")), None);
    assert_eq!(constraint_at(&replacement("0.000001", "0.000001")), None);
    for amount in ["0", "0.0", "-0.5", "1.000001", "2"] {
        assert_eq!(
            constraint_at(&replacement(amount, "1.0")),
            Some(member("amount")),
            "amount {amount}"
        );
    }
    for scale in ["0", "-1.0", "100.00001", "101"] {
        assert_eq!(
            constraint_at(&replacement("0.5", scale)),
            Some(member("noise_frequency_scale")),
            "noise_frequency_scale {scale}"
        );
    }
    let ceiling = CAPPED.replace(
        r#""ceiling_materials": ["minecraft:netherrack"]"#,
        r#""ceiling_materials": []"#,
    );
    assert_eq!(
        constraint_at(&biome(
            "1.26.30",
            "test:x",
            &format!(r#""minecraft:surface_builder": {{"builder": {ceiling}}}"#)
        ))
        .as_deref(),
        Some("minecraft:biome/components/minecraft:surface_builder/builder/ceiling_materials")
    );
}

/// A transformation entry is a name and a weight, in that order.
#[test]
fn a_transformation_entry_is_a_name_then_a_weight() {
    let found = rejected(
        &biome(
            "1.26.30",
            "test:x",
            r#""minecraft:overworld_generation_rules": {"hills_transformation": [[1, "minecraft:forest"]]}"#,
        ),
        &context(),
    );
    assert_eq!(
        error_texts(&found),
        [
            "Weighted biome name entries must be arrays with 2 elements, the first being a string name and the second being a positive weight integer"
        ]
    );
}

/// A climate entry is a category and a weight, in that order.
#[test]
fn a_climate_entry_is_a_category_then_a_weight() {
    let found = rejected(
        &biome(
            "1.26.30",
            "test:x",
            r#""minecraft:overworld_generation_rules": {"generate_for_climates": [[3, "medium"]]}"#,
        ),
        &context(),
    );
    assert_eq!(
        error_texts(&found),
        [
            "Weighted temperature categories must be arrays with 2 elements, the first being a string temperature category and the second being a positive weight integer"
        ]
    );
}

/// Constant height bounds are checked.
#[test]
fn a_height_range_whose_upper_bound_is_no_number_is_refused() {
    let found = rejected(
        &biome(
            "1.26.30",
            "test:x",
            r#""minecraft:surface_material_adjustments": {"adjustments": [{"materials": {}, "height_range": [64, true]}]}"#,
        ),
        &context(),
    );
    assert_eq!(
        error_texts(&found),
        [
            "Incorrect values for height_range bounds - upper bound (second value) should be strictly greater than lower bound (first value)"
        ]
    );
}
