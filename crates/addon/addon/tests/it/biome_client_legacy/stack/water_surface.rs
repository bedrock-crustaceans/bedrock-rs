//! The water surface the client ends up with, a client biome's and the legacy file's
//! together: the legacy `default` entry's water surface replaces every
//! biome's, a client biome's included.

use bedrock_addon::document::{Content, Document};
use bedrock_addon::families::biome_client::BiomeClient;
use bedrock_addon::families::biome_client_legacy::BiomesClientLegacy;
use bedrock_addon::id::BiomeId;

use super::super::common::{PLAINS, biome, context, effective, legacy, merged, path, rgba};

/// A client plains whose water surface is `#123456` at an opacity of 0.5.
fn client_plains() -> Document<BiomeClient> {
    BiomeClient::parse(
        &path(),
        biome(
            "1.21.130",
            PLAINS,
            r##""minecraft:water_appearance": {"surface_color": "#123456", "surface_opacity": 0.5}"##,
        )
        .as_bytes(),
        &context(),
    )
    .unwrap()
}

#[test]
fn a_client_biome_s_water_surface_stands_without_the_legacy_file() {
    let client = client_plains();
    let none = BiomesClientLegacy::default();
    let own = effective(Some(client.value()), &none, &BiomeId::from_static(PLAINS));
    assert_eq!(own.color, Some(rgba(0x12, 0x34, 0x56)));
    assert_eq!(own.opacity, Some(0.5));
    assert!(!own.overridden);
}

#[test]
fn the_legacy_default_overrides_a_client_biome_s_water_colour() {
    let client = client_plains();
    let stack = merged(&[r##"{"biomes": {"default": {"water_surface_color": "#44AFF5"}}}"##]);
    let overridden = effective(
        Some(client.value()),
        legacy(&stack),
        &BiomeId::from_static(PLAINS),
    );
    assert_eq!(overridden.color, Some(rgba(0x44, 0xAF, 0xF5)));
    assert_eq!(overridden.opacity, Some(0.5));
    assert!(overridden.overridden);
}

/// Every other biome gets the default too, without being overridden.
#[test]
fn a_biome_without_a_client_biome_gets_the_legacy_default() {
    let stack = merged(&[r##"{"biomes": {"default": {"water_surface_color": "#44AFF5"}}}"##]);
    let other = legacy(&stack).effective_water_surface(None, None, &BiomeId::parse("a:other"));
    assert_eq!(other.color, Some(rgba(0x44, 0xAF, 0xF5)));
    assert!(!other.overridden);
}

#[test]
fn a_biome_s_own_legacy_entry_wins_over_the_default() {
    let client = client_plains();
    let stack = merged(&[
        r##"{"biomes": {"default": {"water_surface_color": "#44AFF5", "water_surface_transparency": 0.65},
            "plains": {"water_surface_color": "#000001"}}}"##,
    ]);
    let entry = effective(
        Some(client.value()),
        legacy(&stack),
        &BiomeId::from_static(PLAINS),
    );
    assert_eq!(entry.color, Some(rgba(0, 0, 1)));
    assert_eq!(entry.opacity, Some(0.65));
    assert!(entry.overridden);
}

/// The same values are no override.
#[test]
fn the_client_biome_s_own_values_are_no_override() {
    let client = client_plains();
    let same = merged(&[
        r##"{"biomes": {"plains": {"water_surface_color": "#123456", "water_surface_transparency": 0.5}}}"##,
    ]);
    assert!(
        !effective(
            Some(client.value()),
            legacy(&same),
            &BiomeId::from_static(PLAINS)
        )
        .overridden
    );
}
