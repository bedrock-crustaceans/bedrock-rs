//! The components: bounds, height, default biome, clouds and generation, the bind constraints
//! of their members, and the runtime definition's defaults for absent ones.

use bedrock_addon_family_dimension::GeneratorType;

use crate::common::*;

#[test]
fn an_off_grid_bound_is_refused_by_its_bind_constraint() {
    for version in ["1.18.0", "1.21.60"] {
        let d = rejects(&dimension(version, "minecraft:overworld", &bounds(8, 320)));
        assert_eq!(errors(&d), ["8 is not multiple of 16"], "{version}");
        assert_eq!(with_code(&d, "core/not_multiple_of").len(), 1, "{version}");
    }
}

#[test]
fn a_bound_past_512_is_outside_the_accepted_range() {
    for version in ["1.18.0", "1.21.60"] {
        let d = rejects(&dimension(
            version,
            "minecraft:overworld",
            &bounds(-64, 528),
        ));
        let found = with_code(&d, "core/outside_accepted_range");
        assert_eq!(found.len(), 1, "{version}: {d:#?}");
        assert!(
            found[0]
                .code
                .to_string()
                .starts_with("the input is outside of the accepted range")
        );
    }
}

#[test]
fn a_1_26_50_custom_dimension_reads_its_default_biome() {
    let height = r#""minecraft:dimension_height": {"min_y": -64, "height_range": 384}, "minecraft:default_biome": {"biome": "minecraft:plains"}, "minecraft:generation": {"generator_type": "void"}"#;
    // A custom dimension: a vanilla one takes no default biome.
    let document = loads(&dimension("1.26.50", "demo:sky", height));
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(
        document
            .components
            .default_biome
            .as_ref()
            .unwrap()
            .biome
            .as_str(),
        "minecraft:plains"
    );
}

#[test]
fn a_height_range_below_16_is_outside_the_accepted_range() {
    let height = r#""minecraft:dimension_height": {"min_y": -64, "height_range": 8}, "minecraft:default_biome": {"biome": "minecraft:plains"}, "minecraft:generation": {"generator_type": "void"}"#;
    let d = rejects(&dimension("1.26.50", "demo:sky", height));
    assert_eq!(
        with_code(&d, "core/outside_accepted_range").len(),
        1,
        "{d:#?}"
    );
}

#[test]
fn a_height_past_the_range_of_its_members_is_refused() {
    for (min_y, range) in [(513, 16), (-64, 1040)] {
        let d = rejects(&overworld_height(min_y, range));
        assert_eq!(
            with_code(&d, "core/outside_accepted_range").len(),
            1,
            "{min_y} {range}: {d:#?}"
        );
    }
}

#[test]
fn generation_and_its_generator_type_are_required() {
    let d = rejects(&dimension("1.21.60", "minecraft:nether", ""));
    assert_eq!(
        with_code(&d, "core/missing_required_field").len(),
        1,
        "{d:#?}"
    );
    let d = rejects(&dimension(
        "1.21.60",
        "minecraft:nether",
        r#""minecraft:generation": {}"#,
    ));
    assert_eq!(
        with_code(&d, "core/missing_required_field").len(),
        1,
        "{d:#?}"
    );
}

#[test]
fn a_document_without_minecraft_generation_is_rejected() {
    // case-18 (incorrect structure): `minecraft:generation` is a required member of `Components`.
    let d = rejects(&engine("case-18.json"));
    let found = with_code(&d, "core/missing_required_field");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(errors(&d).len(), 1, "{d:#?}");
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:dimension/components/minecraft:generation"
    );
}

#[test]
fn the_void_generator_reads_as_void() {
    let document = loads(&dimension("1.21.60", "minecraft:nether", VOID));
    assert_eq!(
        document.components.generation.generator(),
        Some(GeneratorType::Void)
    );
}

#[test]
fn the_game_s_custom_dimension_inputs_load_clean() {
    // case-5 (a default biome is retained), -6, -10 (a namespaced custom dimension keeps its
    // JSON values), -11.
    for name in ["case-5.json", "case-6.json", "case-10.json", "case-11.json"] {
        let document = loads(&engine(name));
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        assert_eq!(
            document.description.identifier.as_str(),
            "test:custom_dimension"
        );
    }
}

#[test]
fn a_custom_dimension_reads_its_default_biome_and_height() {
    let document = loads(&engine("case-5.json"));
    let biome = document.components.default_biome.as_ref().unwrap();
    assert_eq!(biome.biome.as_str(), "test:my_biome");
    let document = loads(&engine("case-10.json"));
    let height = document.components.dimension_height.as_ref().unwrap();
    assert_eq!((height.min_y, height.height_range), (-32, 128));
}

#[test]
fn clouds_in_range_load_and_set_the_cloud_height() {
    // case-4: an in-range clouds height is added.
    for height in [-512_i16, -64, 0, 192, 512] {
        let document = loads(&render(
            "case-4",
            &["test:custom_dimension", &height.to_string()],
        ));
        assert!(above_info(document.diagnostics()).is_empty(), "{height}");
        assert_eq!(document.components.clouds.as_ref().unwrap().height, height);
        assert_eq!(document.runtime_cloud_height(), height);
    }
}

#[test]
fn a_clouds_height_outside_minus_512_to_512_is_refused() {
    // case-8: an out-of-range clouds height is rejected; the range is −512 to 512.
    for height in ["-513", "513", "1000"] {
        let d = rejects(&render("case-8", &["test:custom_dimension", height]));
        assert_eq!(
            errors(&d),
            // `rangeMessage`: the bounds, not the value.
            ["the input is outside of the accepted range [-512, 512]".to_owned()]
        );
        assert_eq!(
            with_code(&d, "core/outside_accepted_range")[0]
                .location
                .json_path
                .to_string(),
            "minecraft:dimension/components/minecraft:clouds/height"
        );
    }
}

#[test]
fn clouds_need_a_height_and_null_clouds_are_a_type_error() {
    let clouds = |value: &str| {
        dimension(
            "1.26.50",
            "test:custom_dimension",
            &format!(r#""minecraft:clouds": {value}, {VOID}"#),
        )
    };
    assert_eq!(
        with_code(&rejects(&clouds("{}")), "core/missing_required_field").len(),
        1
    );
    assert_eq!(
        with_code(&rejects(&clouds("null")), "core/invalid_type").len(),
        1
    );
}

#[test]
fn the_runtime_definition_takes_the_defaults_of_absent_components() {
    // The runtime definition takes the height or {−64, 384}, the biome or
    // `minecraft:ocean`, the clouds or 128. case-11: no clouds take the default height.
    let bare = loads(&engine("case-11.json"));
    assert!(bare.components.clouds.is_none());
    assert_eq!(bare.runtime_cloud_height(), 128);
    assert_eq!(bare.runtime_default_biome().as_str(), "minecraft:ocean");
    assert_eq!(bare.runtime_height(), (-64, 384));
}

#[test]
fn the_runtime_definition_takes_the_values_the_document_gives() {
    // case-5 (a default biome is retained), -10 (JSON values are kept).
    let biome = loads(&engine("case-5.json"));
    assert_eq!(biome.runtime_default_biome().as_str(), "test:my_biome");
    let height = loads(&engine("case-10.json"));
    assert_eq!(height.runtime_height(), (-32, 128));
}
