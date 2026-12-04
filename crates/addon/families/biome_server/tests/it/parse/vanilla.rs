//! The game's own files: vanilla's plains, retail's beta overrides and 1.26.30 biomes, the
//! drop-4 ice caves, and the engine's unit-test inputs.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_biome_server::component::{
    Builder, Climate, NoiseType, OverworldHeight, SubsurfaceBuilder, SurfaceBuilder, Tags,
    VillageKind, VillageType,
};

use super::super::common::{
    ENGINE_BETA, ENGINE_STABLE, base_game, context, engine, engine_template, fixture, fixtures,
    load_beta, loads, vanilla_plains,
};

/// Vanilla `plains.biome.json` of format 1.21.110 loads without a finding: none of the game's
/// checks, and none of the custom-biome service texts of retail 1.26.45, which are no document
/// rules.
#[test]
fn the_vanilla_plains_loads_without_a_finding() {
    let document = loads(&vanilla_plains(), &context());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn the_vanilla_plains_reads_its_climate_height_surface_builder_and_tags() {
    let document = loads(&vanilla_plains(), &context());
    let biome = document.value();
    assert_eq!(biome.description.identifier.as_str(), "minecraft:plains");
    let climate = biome.components.get::<Climate>().expect("climate");
    assert_eq!(climate.downfall, Some(0.4));
    assert_eq!(
        climate.snow_accumulation.map(|[a, b]| (a, b)),
        Some((0.0, 0.125))
    );
    assert_eq!(
        biome
            .components
            .get::<OverworldHeight>()
            .unwrap()
            .noise_type,
        Some(NoiseType::Lowlands)
    );
    let Builder::Overworld(surface) = &biome.components.get::<SurfaceBuilder>().unwrap().builder
    else {
        panic!("an overworld builder")
    };
    assert_eq!(surface.sea_floor_depth, 7);
    assert_eq!(surface.top_material.name.as_str(), "minecraft:grass_block");
    assert!(
        biome
            .components
            .get::<Tags>()
            .unwrap()
            .contains("bee_habitat")
    );
}

/// Retail 1.26.45's 17 `"beta"` overrides load from a base-game pack with
/// nothing above an info, and each has its tags.
// The files are `behavior_packs/experimental_y_2026_drop_3/biomes/*.biome.json` of the retail
// 1.26.45 GDK build (format "beta"; `dappled_forest`, at 1.26.30, is in `retail_1_26_30`).
#[test]
fn the_retail_beta_overrides_load_from_a_base_game_pack() {
    let files = fixtures("retail_beta_overrides");
    assert_eq!(files.len(), 17);
    for (name, text) in &files {
        let beta = load_beta(text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r:#?}"));
        assert!(
            beta.diagnostics()
                .iter()
                .all(|d| d.severity < Severity::Warning),
            "{name}: {:#?}",
            beta.diagnostics()
        );
        let tags = beta.components.get::<Tags>().expect("tags");
        assert!(tags.contains("has_structure_abandoned_camp"), "{name}");
    }
}

#[test]
fn the_retail_savanna_override_reads_its_village_type() {
    let savanna = fixture("retail_beta_overrides/savanna.biome.json");
    let savanna = load_beta(&savanna, &base_game()).unwrap();
    assert_eq!(
        savanna.components.get::<VillageType>().map(|v| v.kind),
        Some(VillageKind::Savanna)
    );
}

/// Retail `sulfur_caves` and `dappled_forest` load as the newest struct
/// without findings.
// `behavior_packs/vanilla_1.26.30/biomes/sulfur_caves.biome.json` and
// `behavior_packs/experimental_y_2026_drop_3/biomes/dappled_forest.biome.json` of the retail
// 1.26.45 GDK build.
#[test]
fn the_retail_1_26_30_biomes_load_as_the_newest_struct_without_a_finding() {
    for (name, text) in fixtures("retail_1_26_30") {
        let document = loads(&text, &base_game());
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 30));
    }
}

/// Retail `sulfur_caves` has the noise gradient in both builders, specifiers with only `range`
/// and `block`, a negative bound: the absent specifier members take their defaults.
#[test]
fn the_retail_sulfur_caves_specifiers_take_their_defaults() {
    let sulfur = loads(
        &fixture("retail_1_26_30/sulfur_caves.biome.json"),
        &base_game(),
    );
    for builder in [
        &sulfur.components.get::<SurfaceBuilder>().unwrap().builder,
        &sulfur
            .components
            .get::<SubsurfaceBuilder>()
            .unwrap()
            .builder,
    ] {
        let Builder::NoiseGradient(gradient) = builder else {
            panic!("a noise gradient")
        };
        let specifiers = &gradient.noise_block_specifiers;
        assert_eq!(specifiers.len(), 3);
        assert_eq!(specifiers[0].range(), (-0.4, -0.1));
        assert!(
            specifiers
                .iter()
                .all(|s| s.noise().is_empty() && s.threshold() == 0.0)
        );
        assert!(
            specifiers
                .iter()
                .all(|s| s.noise.is_none() && s.threshold.is_none())
        );
    }
}

/// `experimental_y_2026_drop_4/biomes/ice_caves.biome.json` of 1.26.60: format 1.26.30, the
/// noise gradient in both builders with `range`-only specifiers. It loads from the base-game
/// pack without a finding, as the newest struct.
#[test]
fn the_drop_4_ice_caves_biome_loads_as_the_newest_struct_without_a_finding() {
    let document = loads(&fixture("drop_4/ice_caves.biome.json"), &base_game());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 30));
    assert!(!document.version().upgraded);
    for builder in [
        &document.components.get::<SurfaceBuilder>().unwrap().builder,
        &document
            .components
            .get::<SubsurfaceBuilder>()
            .unwrap()
            .builder,
    ] {
        let Builder::NoiseGradient(gradient) = builder else {
            panic!("a noise gradient")
        };
        assert_eq!(gradient.noise_block_specifiers.len(), 5);
        assert_eq!(gradient.noise_block_specifiers[0].range(), (0.5, 0.7));
        assert!(
            gradient
                .noise_block_specifiers
                .iter()
                .all(|s| s.noise.is_none())
        );
    }
}

/// The engine's stable inputs load without a finding, at the version each is written in.
#[test]
fn the_engine_s_stable_biomes_load_without_a_finding() {
    for (name, written) in ENGINE_STABLE {
        let document = loads(&engine(name), &context());
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        let (major, minor, patch) = written;
        assert_eq!(
            document.version().written,
            Some(FormatVersion::new(major, minor, patch)),
            "{name}"
        );
    }
}

/// The engine's template, filled, is an overworld surface builder at 1.21.120, which loads
/// without a finding.
#[test]
fn the_engine_s_surface_builder_template_loads_without_a_finding() {
    let document = loads(&engine_template(), &context());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

/// The engine's two `"beta"` inputs load from a base-game pack without a finding; the first
/// has its environment attributes.
#[test]
fn the_engine_s_beta_biomes_load_from_a_base_game_pack() {
    for name in ENGINE_BETA {
        let beta = load_beta(&engine(name), &base_game())
            .unwrap_or_else(|r| panic!("{name}: {:#?}", r.diagnostics));
        assert!(
            beta.diagnostics().is_empty(),
            "{name}: {:#?}",
            beta.diagnostics()
        );
    }
    let attributes = load_beta(&engine("beta_environment_attributes.json"), &base_game()).unwrap();
    assert!(attributes.environment_attributes.is_some());
}
