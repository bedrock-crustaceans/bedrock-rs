//! An older client biome upgraded step by step to the newest shape: the gates of the steps, the
//! tables they insert from, the steps run alone, and the game's own 1.21.40 files.

use bedrock_addon_core::versioning::Family;
use bedrock_addon_family_biome_client::BiomeClient;
use bedrock_addon_family_biome_client::history::{self, BiomeClientFamily};

use crate::common::{
    as_written_document, beta_apis, biome, component, components, context, document, json,
    load_beta, loads, path, synthesized, texts,
};

mod built_structs;

mod colours;

mod music;

mod precipitation;

mod render_identifiers;

mod sounds;

mod steps;

mod vanilla;

/// No member of a client biome turns the upgrade off.
#[test]
fn no_member_skips_the_upgrades() {
    assert_eq!(<BiomeClientFamily as Family>::SKIP_UPGRADES_KEY, None);
}

/// `history::upgrade` of the struct a version is parsed as gives what `parse` gives.
#[test]
fn upgrading_a_document_parsed_as_written_equals_parsing_it() {
    let cx = context();
    for version in [
        "1.21.40", "1.21.70", "1.21.90", "1.21.100", "1.21.110", "1.21.120", "1.21.130",
    ] {
        let text = as_written_document(version);
        let as_written = BiomeClient::parse_as_written(&path(), text.as_bytes(), &cx)
            .unwrap_or_else(|r| panic!("{version}: {r}"));
        let upgraded = history::upgrade(as_written, &cx).unwrap();
        let parsed = loads(&text, &cx);
        assert_eq!(upgraded.value(), parsed.value(), "{version}");
        assert_eq!(upgraded.version(), parsed.version(), "{version}");
        assert_eq!(upgraded.diagnostics(), parsed.diagnostics(), "{version}");
    }
}

/// A 1.21.120 document of a vanilla water biome is past every step: it keeps its components as
/// written and gets no finding.
#[test]
fn a_1_21_120_document_gets_no_step_insertions() {
    let loaded = loads(
        &biome(
            "1.21.120",
            "minecraft:river",
            r#""minecraft:ambient_sounds": {"addition": {"asset": "a", "chance": 0.5}}"#,
        ),
        &context(),
    );
    assert_eq!(
        components(&loaded),
        json(r#"{"minecraft:ambient_sounds": {"addition": {"asset": "a", "chance": 0.5}}}"#)
    );
    assert!(synthesized(&loaded).is_empty());
    assert!(
        loaded.diagnostics().is_empty(),
        "{:?}",
        texts(loaded.diagnostics())
    );
}

/// A 1.21.120 document is read by the 1.21.120 struct and converted to the newest one.
#[test]
fn a_1_21_120_document_is_marked_upgraded() {
    let loaded = loads(
        &biome(
            "1.21.120",
            "minecraft:river",
            r#""minecraft:ambient_sounds": {"addition": {"asset": "a", "chance": 0.5}}"#,
        ),
        &context(),
    );
    assert!(loaded.version().upgraded);
}

/// A beta document gets none of the steps' insertions.
#[test]
fn a_beta_document_gets_no_step_insertions() {
    let text = document(
        "beta",
        r#"{"description": {"identifier": "minecraft:swampland"}, "components": {}}"#,
    );
    let loaded = load_beta(&text, &beta_apis()).unwrap();
    assert!(loaded.components.is_empty());
    assert!(loaded.diagnostics().is_empty());
}

/// Every `*_BEFORE` constant of the chain, at the last version below it and at the version
/// itself: a document one patch below the gate gets the component, a document at the gate
/// does not.
#[test]
fn every_gate_opens_one_patch_below_its_constant_and_closes_at_it() {
    // (constant, its version's patch in 1.21.x, the biome, the component a step inserts)
    let gates = [
        (
            "FOLIAGE_UPGRADE_BEFORE",
            60,
            "minecraft:pale_garden",
            "minecraft:foliage_appearance",
        ),
        (
            "GRASS_UPGRADE_BEFORE",
            60,
            "minecraft:pale_garden",
            "minecraft:grass_appearance",
        ),
        (
            "DRY_FOLIAGE_UPGRADE_BEFORE",
            70,
            "minecraft:pale_garden",
            "minecraft:dry_foliage_color",
        ),
        (
            "ATMOSPHERE_IDENTIFIER_UPGRADE_BEFORE",
            70,
            "myns:glade",
            "minecraft:atmosphere_identifier",
        ),
        (
            "COLOR_GRADING_IDENTIFIER_UPGRADE_BEFORE",
            70,
            "myns:glade",
            "minecraft:color_grading_identifier",
        ),
        (
            "WATER_IDENTIFIER_UPGRADE_BEFORE",
            70,
            "myns:glade",
            "minecraft:water_identifier",
        ),
        (
            "LIGHTING_IDENTIFIER_UPGRADE_BEFORE",
            80,
            "myns:glade",
            "minecraft:lighting_identifier",
        ),
        (
            "MUSIC_UPGRADE_BEFORE",
            80,
            "minecraft:cherry_grove",
            "minecraft:biome_music",
        ),
        (
            "GRASS_SHADE_UPGRADE_BEFORE",
            100,
            "minecraft:roofed_forest",
            "minecraft:grass_appearance",
        ),
        (
            "PRECIPITATION_COMPONENT_BEFORE",
            110,
            "minecraft:basalt_deltas",
            "minecraft:precipitation",
        ),
        (
            "UNDERWATER_MUSIC_UPGRADE_BEFORE",
            110,
            "minecraft:ocean",
            "minecraft:biome_music",
        ),
        (
            "UNDERWATER_AMBIENT_SOUNDS_COMPONENT_BEFORE",
            120,
            "minecraft:river",
            "minecraft:ambient_sounds",
        ),
    ];
    assert_eq!(gates.len(), 12);
    for (constant, gate, identifier, name) in gates {
        let last = loads(
            &biome(&format!("1.21.{}", gate - 1), identifier, ""),
            &context(),
        );
        assert!(
            synthesized(&last).contains(&name),
            "{constant}: 1.21.{} is below the gate",
            gate - 1
        );
        let at = loads(&biome(&format!("1.21.{gate}"), identifier, ""), &context());
        assert_eq!(
            component(&at, name),
            None,
            "{constant}: 1.21.{gate} is the gate"
        );
    }
}
