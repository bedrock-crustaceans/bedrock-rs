//! The rules on surface builders: the builders the Nether takes, and the noise gradient's block
//! specifiers.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_family_biome_server::component::{Builder, SurfaceBuilder};

use super::super::common::{
    CAPPED, MESA, base_game, context, engine, errors, gradient, has, loads, only, rejected,
    replacing,
};

/// A Nether replacement needs a builder the Nether takes.
#[test]
fn a_nether_replacement_takes_only_the_nether_s_builders() {
    let found = rejected(&replacing("1.26.0", "minecraft:nether", MESA), &context());
    assert!(has(
        &found,
        |c| matches!(c.id(), "biome_server/nether_builders"),
        Severity::Error,
        "Biomes in Nether are only compatible with following Surface Builders: overworld, frozen_ocean, capped, the_end"
    ));
    let capped = loads(&replacing("1.26.0", "minecraft:nether", CAPPED), &context());
    assert!(matches!(
        capped.components.get::<SurfaceBuilder>().unwrap().builder,
        Builder::Capped(_)
    ));
}

/// The engine's input with a swamp surface builder on a biome that replaces a nether biome:
/// "Biomes in Nether are only compatible with following Surface Builders: overworld,
/// `frozen_ocean`, capped, `the_end`", and the document is refused.
#[test]
fn the_engine_s_swamp_builder_in_the_nether_is_refused() {
    let found = rejected(
        &engine("swamp_builder_in_the_nether_1_26_0.json"),
        &context(),
    );
    only(
        &found,
        |c| matches!(c.id(), "biome_server/nether_builders"),
        "minecraft:biome/components/minecraft:surface_builder/builder/type",
    );
    assert!(found.iter().any(|d| d.code.to_string()
        == "Biomes in Nether are only compatible with following Surface Builders: overworld, frozen_ocean, capped, the_end"));
}

/// A subsurface builder has no effect in the Nether (a warning).
#[test]
fn a_subsurface_builder_in_the_nether_is_a_no_effect_warning() {
    let text = replacing("1.26.30", "minecraft:nether", CAPPED).replace(
        r#""minecraft:surface_builder""#,
        &format!(r#""minecraft:subsurface_builder": {{"builder": {CAPPED}}}, "minecraft:surface_builder""#),
    );
    let document = loads(&text, &context());
    assert!(has(
        document.diagnostics(),
        |c| matches!(c.id(), "biome_server/no_effect_in_nether"),
        Severity::Warning,
        "minecraft:subsurface_builder will have no effect on Biomes in the Nether"
    ));
}

const SPECIFIERS: &str =
    "minecraft:biome/components/minecraft:surface_builder/builder/noise_block_specifiers";

/// One specifier of `block` over `[min, max]`, with `noise` when given.
fn specifier(min: f32, max: f32, noise: Option<&str>) -> String {
    let noise = noise.map_or(String::new(), |n| format!(r#""noise": "{n}", "#));
    format!(r#"{{{noise}"range": {{"min": {min}, "max": {max}}}, "block": "minecraft:stone"}}"#)
}

/// A gradient of one specifier over `[0, 1]` whose noise is `noise`.
fn noised(noise: &str) -> String {
    gradient(&specifier(0.0, 1.0, Some(noise)))
}

/// An empty list of specifiers: the member's `min_len(1)`.
#[test]
fn an_empty_specifier_list_is_refused() {
    let found = rejected(&gradient(""), &context());
    let errors_found = errors(&found);
    assert_eq!(errors_found.len(), 1, "{found:#?}");
    assert!(errors_found[0].code.is(&codes::INVALID_VALUE));
    assert_eq!(errors_found[0].location.json_path.to_string(), SPECIFIERS);
}

/// A specifier's `noise` is namespaced, and in the `minecraft` namespace only from a base-game
/// pack.
#[test]
fn a_specifier_noise_follows_the_pack_area() {
    loads(&noised("test:grad"), &context());
    assert!(has(
        &rejected(&noised("minecraft:grad"), &context()),
        |c| matches!(c.id(), "biome_server/namespace_invalid"),
        Severity::Error,
        "string has invalid namespace (minecraft)"
    ));
    assert!(has(
        &rejected(&noised("grad"), &context()),
        |c| matches!(c.id(), "biome_server/namespace_missing"),
        Severity::Error,
        "string must be prefixed with a namespace (eg. namespace:value)"
    ));
    loads(&noised("minecraft:grad"), &base_game());
}

#[test]
fn a_specifier_noise_with_a_space_is_refused() {
    let spaced = rejected(&noised("a b:c"), &context());
    let spaced = errors(&spaced);
    assert_eq!(spaced.len(), 1);
    assert!(spaced[0].code.is(&codes::INVALID_VALUE));
    assert_eq!(
        spaced[0].location.json_path.to_string(),
        format!("{SPECIFIERS}/0/noise")
    );
}

/// An inverted range passes vanilla's pairwise test.
#[test]
fn an_inverted_specifier_range_passes() {
    let inverted = format!(
        "{}, {}",
        specifier(0.5, 0.6, None),
        specifier(0.55, 0.2, None)
    );
    loads(&gradient(&inverted), &context());
}

#[test]
fn overlapping_specifier_ranges_are_refused() {
    let overlapping = format!(
        "{}, {}",
        specifier(0.0, 0.5, None),
        specifier(0.4, 1.0, None)
    );
    let found = rejected(&gradient(&overlapping), &context());
    let texts_found: Vec<String> = errors(&found).iter().map(|d| d.code.to_string()).collect();
    assert_eq!(
        texts_found,
        [
            "The provided NoiseBlockSpecifiers have overlapping ranges. They should be specified as closed intervals [a, b] with optionally overlapping endpoints.",
            "The SurfaceBuilderComponent could not be resolved."
        ]
    );
}

#[test]
fn specifier_ranges_touching_at_an_endpoint_pass() {
    let touching = format!(
        "{}, {}",
        specifier(0.0, 0.4, None),
        specifier(0.4, 1.0, None)
    );
    loads(&gradient(&touching), &context());
}
