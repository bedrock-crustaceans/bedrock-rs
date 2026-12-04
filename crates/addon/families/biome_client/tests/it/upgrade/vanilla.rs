//! The game's first client biomes, 1.21.40 files with identifiers without a namespace (here
//! from retail's `vanilla_1.21.40` slice), through the whole chain.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::ComponentRef;
use bedrock_addon_family_biome_client::component::AmbientSounds;

use crate::common::{
    RENDER_IDS, base_game, component, context, count, fixture, fixture_dir, fixtures, json, load,
    loads, names, payload, synthesized, texts, written,
};

/// Vanilla's 1.21.40 plains, upgraded.
fn upgraded_plains()
-> bedrock_addon_core::document::Document<bedrock_addon_family_biome_client::BiomeClient> {
    loads(
        &fixture("plains_upgraded_from_1_21_40/input.json"),
        &context(),
    )
}

/// Vanilla's 1.21.40 plains file upgrades to the payload of vanilla's current one.
#[test]
fn vanilla_s_1_21_40_plains_upgrades_to_the_current_plains() {
    let loaded = upgraded_plains();
    let expected = json(&fixture("plains_upgraded_from_1_21_40/expected.json"));
    assert_eq!(payload(&written(&loaded)), payload(&expected));
    assert_eq!(loaded.description.identifier.as_str(), "minecraft:plains");
}

#[test]
fn the_upgraded_plains_is_marked_upgraded() {
    assert!(upgraded_plains().version().upgraded);
}

/// The upgrade's one note on the plains is the namespacing of its identifier, an information.
#[test]
fn upgrading_the_plains_tells_its_namespacing_as_an_information() {
    let loaded = upgraded_plains();
    assert_eq!(
        count(loaded.diagnostics(), |c| matches!(
            c.id(),
            "core/identifier_namespaced"
        )),
        1
    );
    assert!(
        loaded
            .diagnostics()
            .iter()
            .all(|d| d.severity == Severity::Info)
    );
}

/// The inserted `ambient_sounds.addition` reads as the constructor's default through its
/// accessor, and is not written.
#[test]
fn the_upgraded_plains_reads_its_absent_addition_as_the_default() {
    let loaded = upgraded_plains();
    let sounds = loaded.components.get::<AmbientSounds>().unwrap();
    assert_eq!(sounds.addition().asset.as_str(), "");
    assert_eq!(sounds.addition().chance, 1.0);
    assert_eq!(sounds.underwater_mood(), "");
}

#[test]
fn every_vanilla_1_21_40_file_upgrades_without_a_warning() {
    let files = fixtures("vanilla_1_21_40");
    assert_eq!(files.len(), 86);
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

/// Each file is named for its identifier, which the chain namespaces.
#[test]
fn every_vanilla_1_21_40_file_is_named_for_its_upgraded_identifier() {
    for (name, text) in fixtures("vanilla_1_21_40") {
        let loaded = loads(&text, &base_game());
        let identifier = loaded.description.identifier.as_str();
        assert_eq!(
            format!(
                "{}.client_biome.json",
                identifier.trim_start_matches("minecraft:")
            ),
            name
        );
    }
}

/// The slice holds 1.21.40, 1.21.60, 1.21.70 and 1.21.100 files: each gets the render
/// identifiers its own version is below the gate of.
#[test]
fn every_vanilla_1_21_40_file_gets_the_render_identifiers_its_version_is_below() {
    for (name, text) in fixtures("vanilla_1_21_40") {
        let loaded = loads(&text, &base_game());
        let version = loaded.version().written.unwrap();
        let present = names(&loaded);
        for id in RENDER_IDS {
            let gate = if id == "minecraft:lighting_identifier" {
                80
            } else {
                70
            };
            if version.patch < gate {
                assert!(present.iter().any(|n| n == id), "{name}: {id}");
            } else {
                assert!(!synthesized(&loaded).contains(&id), "{name}: {id}");
            }
        }
    }
}

#[test]
fn every_vanilla_1_21_40_file_gets_the_underwater_ambience() {
    for (name, text) in fixtures("vanilla_1_21_40") {
        let loaded = loads(&text, &base_game());
        let sounds = loaded.components.get::<AmbientSounds>().expect(&name);
        assert_eq!(sounds.underwater_loop(), "ambient.underwater.loop");
        assert_eq!(sounds.underwater_addition().chance, 0.01);
    }
}

/// The chain's output of the slice: per file, the identifier and each component the chain
/// gave, with `+` before one a step inserted. `BEDROCK_ADDON_BLESS=1` rewrites the file.
#[test]
fn the_upgraded_vanilla_1_21_40_files_match_their_golden_output() {
    let mut lines = String::new();
    for (name, text) in fixtures("vanilla_1_21_40") {
        let loaded = loads(&text, &base_game());
        let written = loaded.version().written.unwrap();
        writeln!(
            lines,
            "{name} {written} -> {}",
            loaded.description.identifier.as_str()
        )
        .unwrap();
        for entry in loaded.components.iter() {
            if let ComponentRef::Typed {
                name, synthesized, ..
            } = entry
            {
                let json = component(&loaded, name).unwrap();
                writeln!(
                    lines,
                    "  {}{name} {}",
                    if synthesized { "+" } else { " " },
                    bedrock_addon_json::compact_text(&json).unwrap()
                )
                .unwrap();
            }
        }
    }
    let path = fixture_dir("vanilla_1_21_40.golden");
    if std::env::var_os("BEDROCK_ADDON_BLESS").is_some() {
        std::fs::write(&path, &lines).unwrap();
    }
    let golden = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        lines == golden,
        "the chain's output differs from {}",
        path.display()
    );
    assert_eq!(golden.lines().filter(|l| !l.starts_with(' ')).count(), 86);
}
