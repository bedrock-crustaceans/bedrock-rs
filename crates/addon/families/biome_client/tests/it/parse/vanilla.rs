//! The game's own client biomes: the 1.26.50 sample packs, retail's 1.26 files, the engine's
//! inputs of 1.26.60 (the documents the game's own unit tests feed its loader) and the drop-4
//! ice caves. A document that loads has no warning or error (an upgrade's notes are
//! information); a refused one names its first error's code, severity and path, and the rest
//! are the loader's closing lines.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_biome_client::component::WaterAppearance;

use crate::common::{
    ENGINE_BETA, ENGINE_LOADED, base_game, context, engine, first_error, fixture, fixtures, load,
    load_beta, loads, rejected, texts,
};

/// Every client biome of the game's 1.26.50 sample packs loads without a warning.
#[test]
fn every_vanilla_sample_loads_without_a_warning() {
    let files = fixtures("vanilla_samples_1_26_50");
    assert_eq!(files.len(), 89);
    for (name, text) in &files {
        let loaded = load(text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r}"));
        assert!(
            loaded
                .diagnostics()
                .iter()
                .all(|d| d.severity < Severity::Warning),
            "{name}: {:?}",
            texts(loaded.diagnostics())
        );
    }
}

/// Retail's 1.26.0 and 1.26.30 files load without a finding.
#[test]
fn retail_s_1_26_files_load_without_a_finding() {
    for (name, text) in fixtures("retail_1_26_stamps") {
        let loaded = load(&text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r}"));
        assert!(loaded.diagnostics().is_empty(), "{name}");
    }
}

#[test]
fn retail_s_dappled_forest_reads_its_water_surface_opacity() {
    let text = fixture("retail_1_26_stamps/dappled_forest.client_biome.json");
    let loaded = loads(&text, &base_game());
    let water = loaded.components.get::<WaterAppearance>().unwrap();
    assert_eq!(water.surface_opacity, Some(1.0));
}

#[test]
fn the_engine_s_stable_inputs_load_without_a_warning() {
    for name in ENGINE_LOADED {
        let document = loads(&engine(name), &context());
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|d| d.severity < Severity::Warning),
            "{name}: {:#?}",
            document.diagnostics()
        );
    }
}

#[test]
fn the_engine_s_beta_inputs_load_from_a_base_game_pack_without_a_finding() {
    for name in ENGINE_BETA {
        let beta = load_beta(&engine(name), &base_game())
            .unwrap_or_else(|r| panic!("{name}: {:#?}", r.diagnostics));
        assert!(
            beta.diagnostics().is_empty(),
            "{name}: {:#?}",
            beta.diagnostics()
        );
    }
}

/// An empty `minecraft:cubemap_identifier` is refused: its member is required.
#[test]
fn the_engine_s_empty_cubemap_is_refused_for_its_missing_member() {
    first_error(
        &rejected(&engine("empty_cubemap_1_21_130.json"), &context()),
        |c| matches!(c.id(), "core/missing_required_field"),
        "minecraft:client_biome/components/minecraft:cubemap_identifier/cubemap_identifier",
    );
}

#[test]
fn the_engine_s_1_21_39_input_is_below_the_floor() {
    first_error(
        &rejected(&engine("below_the_floor_1_21_39.json"), &context()),
        |c| matches!(c.id(), "biome_client/cannot_load"),
        "format_version",
    );
}

/// An `{asset, chance}` addition in a 1.21.90 document is a type error: the legacy parser reads
/// it with the 1.21.90 struct, whose `addition` is a sound name.
#[test]
fn the_engine_s_object_additions_in_1_21_90_are_type_errors() {
    for name in [
        "object_addition_1_21_90.json",
        "object_addition_with_render_identifiers_1_21_90.json",
    ] {
        first_error(
            &rejected(&engine(name), &context()),
            |c| matches!(c.id(), "core/invalid_type"),
            "minecraft:client_biome/components/minecraft:ambient_sounds/addition",
        );
    }
}

/// A `water_appearance` with neither colour nor opacity breaks the game's constraint.
#[test]
fn the_engine_s_empty_water_appearances_are_refused() {
    for name in [
        "empty_water_appearance_1_21_70.json",
        "empty_water_appearance_1_21_90.json",
    ] {
        let found = rejected(&engine(name), &context());
        first_error(
            &found,
            |c| matches!(c.id(), "biome_client/water_empty"),
            "minecraft:client_biome/components/minecraft:water_appearance",
        );
        assert_eq!(
            found.iter().next().unwrap().code.to_string(),
            "No surface color or opacity specified. Specify one or remove the component."
        );
    }
}

/// `environment_attributes` is a member of the beta struct only: in the 1.21.130 slice, read
/// with the strict error mask (0xfffc), it is an unknown member, an error, and the document is
/// refused.
#[test]
fn the_engine_s_environment_attributes_outside_the_beta_document_are_refused() {
    let found = load(
        &engine("environment_attributes_in_1_21_130.json"),
        &context(),
    )
    .expect_err("refused");
    first_error(
        &found.diagnostics,
        |c| matches!(c.id(), "core/unrecognized_field"),
        "minecraft:client_biome/environment_attributes",
    );
}

/// `experimental_y_2026_drop_4/biomes/ice_caves.client_biome.json` of 1.26.60 loads from the
/// base-game pack without a finding.
#[test]
fn the_drop_4_ice_caves_loads_without_a_finding() {
    let document = loads(&fixture("drop4/ice_caves.client_biome.json"), &base_game());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}
