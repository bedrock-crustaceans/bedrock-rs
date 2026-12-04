//! The components a biome reads: the noise gradient and its specifiers, and the beta struct's
//! environment attributes.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_family_biome_server::FloatOperation;
use bedrock_addon_family_biome_server::component::{Builder, SubsurfaceBuilder, SurfaceBuilder};

use super::super::common::{
    base_game, beta_with_an_attribute, context, errors, fixture, gradient, load_beta, loads,
    noise_gradient_builders, rejected, with,
};

/// The noise gradient and the subsurface builder from 1.26.30.
#[test]
fn the_noise_gradient_is_a_surface_and_a_subsurface_builder_at_1_26_30() {
    let document = loads(&noise_gradient_builders("1.26.30"), &context());
    assert!(matches!(
        document.components.get::<SurfaceBuilder>().unwrap().builder,
        Builder::NoiseGradient(_)
    ));
    assert!(matches!(
        document
            .components
            .get::<SubsurfaceBuilder>()
            .unwrap()
            .builder,
        Builder::NoiseGradient(_)
    ));
}

/// A `range` in a form other than `{min, max}`: the range is a composite in the game's schema,
/// and its loader logs "expected an
/// object" with code 8, which the strict mask 0xfffc
/// of every biome slice counts: the biome is refused.
#[test]
fn a_specifier_range_in_another_form_refuses_the_biome() {
    let at = "minecraft:biome/components/minecraft:surface_builder/builder/noise_block_specifiers/0/range";
    for range in ["[0.0, 0.4]", "0.4"] {
        let found = rejected(
            &gradient(&format!(
                r#"{{"range": {range}, "block": "minecraft:stone"}}"#
            )),
            &context(),
        );
        let errors_found = errors(&found);
        assert_eq!(errors_found.len(), 1, "{range}: {found:#?}");
        assert!(matches!(errors_found[0].code.id(), "core/invalid_type"));
        assert!(!errors_found[0].kept);
        assert_eq!(errors_found[0].location.json_path.to_string(), at);
    }
}

/// A beta biome reads its environment attribute, and is a beta document.
#[test]
fn a_beta_biome_reads_its_environment_attributes() {
    let beta = load_beta(&beta_with_an_attribute(), &base_game()).expect("a beta biome");
    let attribute = beta
        .environment_attributes
        .as_ref()
        .and_then(|a| a.experimental_float_attr_1.as_ref())
        .expect("the attribute");
    assert_eq!(attribute.value, 1.0);
    assert_eq!(attribute.operation, FloatOperation::Add);
    assert!(beta.version().beta);
}

/// The beta struct follows the 1.26.51 headers (the 1.26.30 noise gradient and
/// `environment_attributes`), not the 1.26.20 binary's Beta
/// (`the_beta_struct_refuses_the_dev_1_26_20_noise_gradient` pins the dev file). The game's
/// 1.26.20 reads the dev file; we follow the newer headers.
#[test]
fn the_beta_struct_reads_the_1_26_30_noise_gradient() {
    let gradient = fixture("retail_1_26_30/sulfur_caves.biome.json").replacen(
        r#""format_version": "1.26.30""#,
        r#""format_version": "beta""#,
        1,
    );
    let beta = load_beta(&gradient, &base_game()).expect("the 1.26.30 shape");
    assert!(beta.diagnostics().is_empty(), "{:#?}", beta.diagnostics());
    let _ = Content::to_json(beta.value()).unwrap();
}

/// The dev 1.26.20 beta `sulfur_caves` uses the noise
/// gradient's first shape, which our beta struct (the 1.26.51 one) does not take (ours;
/// vanilla 1.26.20 loads it, 1.26.45 does not).
// `behavior_packs/experimental_y_2026_drop_2/biomes/sulfur_caves.biome.json` of the GDK
// Dev-1.26.2004 build.
#[test]
fn the_beta_struct_refuses_the_dev_1_26_20_noise_gradient() {
    let text = fixture("dev_1_26_20/sulfur_caves.biome.json");
    let found = load_beta(&text, &base_game()).expect_err("rejected");
    let missing = with(&found.diagnostics, |c| {
        matches!(c.id(), "core/missing_required_field")
    });
    assert_eq!(missing.len(), 1, "{:#?}", found.diagnostics);
    assert_eq!(missing[0].severity, Severity::Error);
    assert_eq!(
        missing[0].location.json_path.to_string(),
        "minecraft:biome/components/minecraft:subsurface_builder/builder/noise_descriptor"
    );
    let unrecognized: Vec<String> = with(&found.diagnostics, |c| {
        matches!(c.id(), "core/unrecognized_field")
    })
    .iter()
    .map(|d| d.location.json_path.to_string())
    .collect();
    for member in ["noise_seed_string", "gradient_blocks"] {
        assert!(
            unrecognized.contains(&format!(
                "minecraft:biome/components/minecraft:subsurface_builder/builder/{member}"
            )),
            "{member}: {unrecognized:#?}"
        );
    }
}
