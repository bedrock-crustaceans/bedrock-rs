//! Writing a biome back: each struct writes its own version, a loaded biome reads back as it
//! was, and the path a built biome is placed at.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{ComponentRef, Content, JsonDocument as _, Placed};
use bedrock_addon_core::id::BiomeId;
use bedrock_addon_family_biome_server::Biome;
use bedrock_addon_family_biome_server::history::BiomeHistory;

use super::common::{
    ENGINE_BETA, ENGINE_STABLE, base_game, beta_with_an_attribute, biome, context, empty_beta,
    engine, engine_template, errors, fixture, fixtures, load_beta, loads, noise_gradient_builders,
    path, texts, vanilla_plains,
};

/// Writes `biome` and reads the text back strictly: the read holds the same components and
/// description (a synthesized component reads back as written), and writing it again gives
/// the same text (value level).
#[track_caller]
fn round_trip(biome: &Biome) {
    let written = biome.to_json().expect("the biome writes");
    let again = loads(&written, &context());
    assert!(
        errors(again.diagnostics()).is_empty()
            && texts(again.diagnostics(), Severity::Warning).is_empty(),
        "the rewrite reads back cleanly: {:?}",
        again.diagnostics()
    );
    let entries = |b: &Biome| -> Vec<String> {
        b.components
            .iter()
            .map(|entry| match entry {
                ComponentRef::Typed { name, value, .. } => format!("{name} {value:?}"),
                other => format!("{other:?}"),
            })
            .collect()
    };
    assert_eq!(
        entries(again.value()),
        entries(biome),
        "the rewrite reads back equal"
    );
    assert_eq!(again.value().description, biome.description);
    assert_eq!(again.to_json().unwrap(), written, "the rewrite is stable");
}

/// Writes the beta biome `text` loads as and reads it back: the same value, the same text.
#[track_caller]
fn beta_round_trip(name: &str, text: &str) {
    let beta = load_beta(text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r:#?}"));
    let written = beta.to_json().unwrap();
    let again = load_beta(&written, &base_game()).unwrap();
    assert_eq!(again.value(), beta.value(), "{name}");
    assert_eq!(again.to_json().unwrap(), written, "{name}");
}

#[test]
fn every_struct_writes_its_own_version_and_reads_back() {
    for version in ["1.21.110", "1.21.120", "1.26.0", "1.26.30"] {
        let text = biome(
            version,
            "test:x",
            r#""minecraft:climate": {"temperature": 0.5}, "minecraft:tags": {"tags": ["a"]}"#,
        );
        let written =
            Biome::parse_as_written(&path(), text.as_bytes(), &context()).expect("parses");
        assert_eq!(written.value().parsed_version().to_string(), version);
        let json = written.to_json().expect("writes");
        let again =
            Biome::parse_as_written(&path(), json.as_bytes(), &context()).expect("reads back");
        assert_eq!(again.value(), written.value(), "{version}");
    }
}

#[test]
fn the_beta_struct_writes_the_beta_version() {
    let written =
        Biome::parse_as_written(&path(), empty_beta().as_bytes(), &base_game()).expect("parses");
    assert!(matches!(written.value(), BiomeHistory::Beta(_)));
    assert!(
        written
            .to_json()
            .unwrap()
            .contains(r#""format_version":"beta""#)
            || written
                .to_json()
                .unwrap()
                .contains(r#""format_version": "beta""#)
    );
}

/// The vanilla plains, upgraded with its synthesized village type, reads back as it was.
#[test]
fn the_vanilla_plains_round_trips() {
    round_trip(loads(&vanilla_plains(), &context()).value());
}

#[test]
fn the_noise_gradient_builders_round_trip() {
    round_trip(loads(&noise_gradient_builders("1.26.30"), &context()).value());
}

#[test]
fn a_beta_biome_with_an_attribute_round_trips() {
    beta_round_trip("attribute", &beta_with_an_attribute());
}

#[test]
fn the_retail_beta_overrides_round_trip() {
    for (name, text) in fixtures("retail_beta_overrides") {
        beta_round_trip(&name, &text);
    }
}

#[test]
fn the_retail_1_26_30_biomes_round_trip() {
    for (_, text) in fixtures("retail_1_26_30") {
        round_trip(loads(&text, &base_game()).value());
    }
}

#[test]
fn the_drop_4_ice_caves_biome_round_trips() {
    round_trip(loads(&fixture("drop_4/ice_caves.biome.json"), &base_game()).value());
}

#[test]
fn the_engine_s_stable_biomes_round_trip() {
    for (name, _) in ENGINE_STABLE {
        round_trip(loads(&engine(name), &context()).value());
    }
}

#[test]
fn the_engine_s_surface_builder_template_round_trips() {
    round_trip(loads(&engine_template(), &context()).value());
}

#[test]
fn the_engine_s_beta_biomes_round_trip() {
    for name in ENGINE_BETA {
        beta_round_trip(name, &engine(name));
    }
}

/// `Placed::default_path` is `biomes/<namespace>/<name>.json`.
#[test]
fn the_default_path_is_below_biomes() {
    let biome = Biome::new(BiomeId::from_static("demo:glade"));
    assert_eq!(biome.default_path().as_str(), "biomes/demo/glade.json");
}
