//! Writing a client biome back: round trips of written and upgraded documents, the written
//! shape, documents built in code and their default path.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::BiomeId;
use bedrock_addon_family_biome_client::component::{
    AmbientSounds, BiomeClientComponent, BiomeMusic, GrassAppearance, SkyColor, SoundAddition,
};
use bedrock_addon_family_biome_client::{Beta, BiomeClient, Color255Rgb};

use crate::common::{
    BETA, ENGINE_BETA, ENGINE_LOADED, LEGACY_1_21_45, as_written_document, base_game, beta_apis,
    biome, component, context, document, empty_addition, engine, every_component, fixture,
    fixtures, json, load, load_beta, loads, path, payload, upgraded_grass, upgraded_music, written,
};

/// Every component of the newest format is written as it was read, strictly read again, and
/// written identically, by `to_json` and by `write_json`.
#[test]
fn the_newest_document_writes_back_what_it_read() {
    let text = every_component();
    let loaded = loads(&text, &context());
    assert_eq!(written(&loaded), json(&text));
    let once = loaded.to_json().unwrap();
    let again = loads(&once, &context());
    assert_eq!(again.value(), loaded.value());
    assert_eq!(again.to_json().unwrap(), once);
    let mut bytes = Vec::new();
    loaded
        .write_json(&mut bytes, bedrock_addon_json::WriteStyle::default())
        .unwrap();
    assert_eq!(String::from_utf8(bytes).unwrap(), once);
}

/// A member the author did not write is not written back; its accessor gives the default.
#[test]
fn an_absent_member_is_not_written_back() {
    let text = biome(
        "1.21.130",
        "myns:glade",
        r#""minecraft:grass_appearance": {}, "minecraft:biome_music": {}, "minecraft:foliage_appearance": {}"#,
    );
    let loaded = loads(&text, &context());
    assert_eq!(written(&loaded), json(&text));
}

/// A document built in code with two components.
fn built() -> BiomeClient {
    let mut built = BiomeClient::new(BiomeId::from_static("demo:glade"));
    built
        .components
        .insert(SkyColor::new(Color255Rgb::Hex("#102030".to_owned())));
    built.components.insert(AmbientSounds {
        addition: Some(SoundAddition::new(
            bedrock_addon_core::id::Id::parse("ambient.cave"),
            0.5,
        )),
        ..AmbientSounds::default()
    });
    built
}

#[test]
fn a_built_document_writes_the_newest_document() {
    let text = built().to_json().unwrap();
    assert_eq!(
        json(&text),
        json(
            r##"{"format_version": "1.21.130", "minecraft:client_biome": {
                "description": {"identifier": "demo:glade"},
                "components": {"minecraft:sky_color": {"sky_color": "#102030"},
                    "minecraft:ambient_sounds": {"addition": {"asset": "ambient.cave", "chance": 0.5}}}}}"##
        )
    );
}

#[test]
fn a_built_document_reads_back_equal() {
    let built = built();
    let loaded = loads(&built.to_json().unwrap(), &context());
    assert_eq!(*loaded.value(), built);
}

#[test]
fn a_component_converts_into_the_component_enum() {
    let sky: BiomeClientComponent = SkyColor::new(Color255Rgb::Array([1, 2, 3])).into();
    assert!(matches!(sky, BiomeClientComponent::SkyColor(_)));
}

/// `Placed::default_path` is `biomes/<namespace>/<name>.json`, and `biomes/<name>.json` for a
/// `minecraft:` biome, for the stable and the beta document alike.
#[test]
fn the_default_path_is_below_biomes_by_namespace() {
    let glade = BiomeId::from_static("demo:glade");
    assert_eq!(
        BiomeClient::new(glade.clone()).default_path().as_str(),
        "biomes/demo/glade.json"
    );
    assert_eq!(
        Beta::new(glade).default_path().as_str(),
        "biomes/demo/glade.json"
    );
    let plains = BiomeId::from_static("minecraft:plains");
    assert_eq!(
        BiomeClient::new(plains.clone()).default_path().as_str(),
        "biomes/plains.json"
    );
    assert_eq!(
        Beta::new(plains).default_path().as_str(),
        "biomes/plains.json"
    );
}

/// A hex colour and an array colour are written back as the author wrote them.
#[test]
fn a_hex_or_rgb_array_colour_writes_back_as_read() {
    for (component, member) in [
        ("sky_color", "sky_color"),
        ("dry_foliage_color", "color"),
        ("foliage_appearance", "color"),
        ("grass_appearance", "color"),
        ("water_appearance", "surface_color"),
    ] {
        for good in [r##""#a0B1c2""##, "[0, 128, 255]"] {
            let text = biome(
                "1.21.130",
                "myns:glade",
                &format!(r#""minecraft:{component}": {{"{member}": {good}}}"#),
            );
            let loaded = loads(&text, &context());
            assert_eq!(written(&loaded), json(&text), "{component} {good}");
        }
    }
}

#[test]
fn a_clamped_colour_writes_back_as_the_author_wrote_it() {
    let text = biome(
        "1.21.130",
        "myns:glade",
        r#""minecraft:sky_color": {"sky_color": [-1, 256, 255]}"#,
    );
    let loaded = loads(&text, &context());
    assert_eq!(written(&loaded), json(&text));
}

/// Every client biome of the game's 1.26.50 sample packs writes back the payload it read.
#[test]
fn every_vanilla_sample_writes_back_what_it_read() {
    for (name, text) in fixtures("vanilla_samples_1_26_50") {
        let loaded = load(&text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r}"));
        assert_eq!(payload(&written(&loaded)), payload(&json(&text)), "{name}");
    }
}

/// What the chain gives of the game's 1.21.40 files is a document the newest struct reads back
/// unchanged and without a finding.
#[test]
fn every_upgraded_vanilla_1_21_40_file_reads_back_unchanged() {
    for (name, text) in fixtures("vanilla_1_21_40") {
        let loaded = loads(&text, &base_game());
        let again = loads(&loaded.to_json().unwrap(), &base_game());
        assert_eq!(written(&again), written(&loaded), "{name}");
        assert!(again.diagnostics().is_empty(), "{name}");
    }
}

/// A 1.21.130 input writes back what it read; an upgraded one writes its upgraded value, which
/// reads back to the same written value and writes the same text again.
#[test]
fn the_engine_s_stable_inputs_write_back_what_they_read() {
    for name in ENGINE_LOADED {
        let text = engine(name);
        let document = loads(&text, &context());
        if document.version().upgraded {
            let once = document.to_json().unwrap();
            let again = loads(&once, &context());
            // The same components and description; only the read-back's "synthesized" marks
            // differ, which are not written.
            assert_eq!(again.description, document.description, "{name}");
            assert_eq!(written(&again), json(&once), "{name}");
            assert_eq!(again.to_json().unwrap(), once, "{name}");
        } else {
            assert_eq!(written(&document), json(&text), "{name}");
        }
    }
}

#[test]
fn the_engine_s_beta_inputs_read_back_equal() {
    for name in ENGINE_BETA {
        let beta = load_beta(&engine(name), &base_game())
            .unwrap_or_else(|r| panic!("{name}: {:#?}", r.diagnostics));
        let once = beta.to_json().unwrap();
        let again = load_beta(&once, &base_game()).unwrap();
        assert_eq!(again.value(), beta.value(), "{name}");
        assert_eq!(again.to_json().unwrap(), once, "{name}");
    }
}

#[test]
fn the_drop_4_ice_caves_writes_back_what_it_read() {
    let text = fixture("drop4/ice_caves.client_biome.json");
    let document = loads(&text, &base_game());
    assert_eq!(payload(&written(&document)), payload(&json(&text)));
}

/// A beta document is written back unchanged, `"beta"` included, and read back equal.
#[test]
fn a_beta_document_writes_back_what_it_read() {
    let text = document("beta", BETA);
    for cx in [beta_apis(), base_game()] {
        let loaded = load_beta(&text, &cx).unwrap_or_else(|r| panic!("{r}"));
        let written = json(&loaded.to_json().unwrap());
        assert_eq!(payload(&written), Some(&json(BETA)));
        assert_eq!(
            written.as_object().unwrap().get("format_version"),
            Some(&"beta".into())
        );
        let again = load_beta(&loaded.to_json().unwrap(), &cx).unwrap();
        assert_eq!(again.value(), loaded.value());
    }
}

/// Each struct of the chain writes the document back in its own version, as it was written.
#[test]
fn a_document_parsed_as_written_writes_back_as_written() {
    let cx = context();
    for version in [
        "1.21.40", "1.21.70", "1.21.90", "1.21.100", "1.21.110", "1.21.120", "1.21.130",
    ] {
        let text = as_written_document(version);
        let as_written = BiomeClient::parse_as_written(&path(), text.as_bytes(), &cx)
            .unwrap_or_else(|r| panic!("{version}: {r}"));
        assert_eq!(
            json(&as_written.to_json().unwrap()),
            json(&text),
            "{version}"
        );
    }
}

/// A legacy document keeps its `format_version` and its bare identifier as written.
#[test]
fn a_legacy_struct_writes_back_as_written() {
    let as_written =
        BiomeClient::parse_as_written(&path(), LEGACY_1_21_45.as_bytes(), &context()).unwrap();
    assert_eq!(json(&as_written.to_json().unwrap()), json(LEGACY_1_21_45));
}

#[test]
fn a_beta_struct_parsed_as_written_writes_back_as_written() {
    let text = document(
        "beta",
        r#"{"description": {"identifier": "myns:glade"}, "components": {}, "environment_attributes": {}}"#,
    );
    for cx in [beta_apis(), base_game()] {
        let as_written = BiomeClient::parse_as_written(&path(), text.as_bytes(), &cx).unwrap();
        assert_eq!(json(&as_written.to_json().unwrap()), json(&text));
    }
}

/// What is written of an upgraded document whose `addition` was empty loads again, equal.
#[test]
fn an_upgraded_document_without_its_empty_addition_reads_back_equal() {
    let loaded = loads(&empty_addition(), &context());
    let again = loads(&loaded.to_json().unwrap(), &context());
    assert_eq!(again.value(), loaded.value());
}

/// What is written of an upgraded grass appearance loads again, `grass_is_shaded` still absent
/// and still read `false`.
#[test]
fn an_upgraded_grass_appearance_reads_back_without_grass_is_shaded() {
    for loaded in upgraded_grass() {
        let written = component(&loaded, "minecraft:grass_appearance").unwrap();
        let again = loads(&loaded.to_json().unwrap(), &context());
        assert_eq!(
            component(&again, "minecraft:grass_appearance"),
            Some(written)
        );
        let grass = again.components.get::<GrassAppearance>().unwrap();
        assert!(!grass.grass_is_shaded());
    }
}

/// What is written of an upgraded biome music loads again, `underwater_music` still absent and
/// still read `false`.
#[test]
fn an_upgraded_biome_music_reads_back_without_underwater_music() {
    let loaded = loads(&upgraded_music(), &context());
    let again = loads(&loaded.to_json().unwrap(), &context());
    assert_eq!(
        component(&again, "minecraft:biome_music"),
        component(&loaded, "minecraft:biome_music")
    );
    assert!(
        !again
            .components
            .get::<BiomeMusic>()
            .unwrap()
            .underwater_music()
    );
}
