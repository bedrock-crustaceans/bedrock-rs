//! An older biome upgraded to the newest struct: the 1.26.0 step run alone (its insertions key
//! on the identifier, so each test runs it for the identifiers of its table and for one outside
//! it), the steps as a load runs them, and the upgrade of a document as written.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::{ComponentRef, JsonDocument as _};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct, Versioned};
use bedrock_addon_family_biome_server::Biome;
use bedrock_addon_family_biome_server::component::{Tags, VillageKind, VillageType};
use bedrock_addon_family_biome_server::history::{self, BiomeHistory, v1_21_120, v1_26_0};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::JsonSlice;
use bedrock_addon_json::Value;

use super::common::{
    base_game, biome, context, empty_beta, fixtures, load_beta, loads, path, vanilla_plains,
};

/// The 1.26.0 step run on `components` for the biome `identifier`.
fn step_1_26_0(identifier: &str, components: &str) -> v1_26_0::Biome {
    let text = format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}"#
    );
    let load = LoadContext::detached();
    let version = <v1_21_120::Biome as Versioned>::VERSION;
    let parse = ParseCx {
        load: &load,
        written: FormatVersionInput {
            version: Some(version),
            beta_literal: false,
            prerelease: false,
        },
        original_version: version,
        at: JsonPath::new(),
    };
    let mut diagnostics = Diagnostics::default();
    let biome = v1_21_120::Biome::parse(JsonSlice::new(&text), &parse, &mut diagnostics)
        .expect("the input parses");
    let mut out = Diagnostics::default();
    let next = biome.upgrade(&mut UpgradeCx {
        load: &load,
        original_version: version,
        identifier,
        actor_type: ActorType::Mob,
        skip_section_a: false,
        reading: load.reading,
        diagnostics: &mut out,
    });
    assert!(out.is_empty(), "the step reports nothing");
    next
}

/// Each identifier of `identifiers` gets `kind`; a custom biome and an existing village type
/// are left alone.
fn village(identifiers: &[&str], kind: VillageKind) {
    for identifier in identifiers {
        let next = step_1_26_0(identifier, "");
        assert!(
            next.components.get::<VillageType>().map(|v| v.kind) == Some(kind),
            "the village type is inserted",
        );
    }
    let custom = step_1_26_0("test:plains", "");
    assert!(
        custom.components.get::<VillageType>().is_none(),
        "a custom biome gets none",
    );
}

/// Each identifier of `identifiers` gets `tags` appended, `minecraft:tags` created when absent,
/// and a tag already present is not repeated (the game would repeat it).
fn tags(identifiers: &[&str], tags: &[&str]) {
    for identifier in identifiers {
        let created = step_1_26_0(identifier, "");
        let created: Vec<&str> = created
            .components
            .get::<Tags>()
            .map_or_default(|t| t.tags.iter().map(String::as_str).collect());
        let wanted: Vec<&str> = tags.to_vec();
        assert!(
            created.iter().filter(|t| wanted.contains(t)).count() == wanted.len(),
            "the tags are appended to a created component",
        );
        let present = step_1_26_0(
            identifier,
            &format!(r#""minecraft:tags": {{"tags": ["own", "{}"]}}"#, tags[0]),
        );
        let present: Vec<String> = present.components.get::<Tags>().unwrap().tags.clone();
        assert!(present[0] == "own", "the author's tags stay first");
        assert!(
            present.iter().filter(|t| *t == tags[0]).count() == 1,
            "a present tag is not appended again",
        );
    }
    let custom = step_1_26_0("test:ocean", "");
    assert!(
        custom.components.get::<Tags>().is_none(),
        "a custom biome gets none",
    );
}

#[test]
fn plains_sunflower_plains_and_meadow_get_the_default_village_type() {
    village(
        &[
            "minecraft:plains",
            "minecraft:sunflower_plains",
            "minecraft:meadow",
        ],
        VillageKind::Default,
    );
}

#[test]
fn the_desert_gets_the_desert_village_type() {
    village(&["minecraft:desert"], VillageKind::Desert);
}

#[test]
fn ice_plains_get_the_ice_village_type() {
    village(&["minecraft:ice_plains"], VillageKind::Ice);
}

#[test]
fn the_taigas_get_the_taiga_village_type() {
    village(
        &[
            "minecraft:taiga",
            "minecraft:taiga_hills",
            "minecraft:cold_taiga",
            "minecraft:cold_taiga_hills",
        ],
        VillageKind::Taiga,
    );
}

#[test]
fn the_savanna_gets_the_savanna_village_type() {
    village(&["minecraft:savanna"], VillageKind::Savanna);
}

#[test]
fn the_oceans_get_fast_fishing_and_high_seas() {
    tags(
        &[
            "minecraft:legacy_frozen_ocean",
            "minecraft:ocean",
            "minecraft:deep_ocean",
            "minecraft:warm_ocean",
            "minecraft:deep_warm_ocean",
            "minecraft:lukewarm_ocean",
            "minecraft:deep_lukewarm_ocean",
            "minecraft:cold_ocean",
            "minecraft:deep_cold_ocean",
            "minecraft:frozen_ocean",
            "minecraft:deep_frozen_ocean",
        ],
        &["fast_fishing", "high_seas"],
    );
}

#[test]
fn the_swamps_and_the_mangrove_swamp_get_slime() {
    tags(
        &[
            "minecraft:swampland",
            "minecraft:swampland_mutated",
            "minecraft:mangrove_swamp",
        ],
        &["slime"],
    );
}

#[test]
fn the_swamps_get_swamp_water_huge_mushroom() {
    tags(
        &["minecraft:swampland", "minecraft:swampland_mutated"],
        &["swamp_water_huge_mushroom"],
    );
}

#[test]
fn the_mesas_get_surface_mineshaft() {
    tags(
        &[
            "minecraft:mesa",
            "minecraft:mesa_plateau_stone",
            "minecraft:mesa_plateau",
            "minecraft:mesa_bryce",
            "minecraft:mesa_plateau_stone_mutated",
            "minecraft:mesa_plateau_mutated",
        ],
        &["surface_mineshaft"],
    );
}

/// Whether `document` has the component `name`, synthesized by a step.
fn synthesized(document: &Biome, name: &str) -> bool {
    document.components.iter().any(|entry| {
        matches!(
            entry,
            ComponentRef::Typed {
                name: written,
                synthesized: true,
                ..
            } if written == name
        )
    })
}

/// The tags of a loaded biome.
fn tags_of(document: &Biome) -> Vec<String> {
    document
        .components
        .get::<Tags>()
        .map_or_default(|t| t.tags.clone())
}

/// The vanilla plains is written and parsed as 1.21.110, and upgraded to
/// the newest struct.
#[test]
fn the_vanilla_plains_is_parsed_as_1_21_110_and_upgraded() {
    let document = loads(&vanilla_plains(), &context());
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 21, 110))
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 110));
    assert!(document.version().upgraded);
}

/// The 1.26.0 step gives the vanilla plains its village type, synthesized.
#[test]
fn the_vanilla_plains_gets_a_synthesized_default_village_type() {
    let document = loads(&vanilla_plains(), &context());
    let biome = document.value();
    assert_eq!(
        biome.components.get::<VillageType>().map(|v| v.kind),
        Some(VillageKind::Default)
    );
    assert!(synthesized(biome, "minecraft:village_type"));
}

/// The parse-as-written stage keeps the struct the version selects, and the upgrade gives
/// what `parse` gives.
#[test]
fn the_upgraded_vanilla_plains_equals_its_direct_parse() {
    let text = vanilla_plains();
    let written = Biome::parse_as_written(&path(), text.as_bytes(), &context()).expect("parses");
    assert!(matches!(
        written.value(),
        history::BiomeHistory::V1_21_110(_)
    ));
    let upgraded = history::upgrade(written, &context()).expect("upgrades");
    let parsed = loads(&text, &context());
    assert_eq!(upgraded.value(), parsed.value());
}

const CLIMATE: &str = r#""minecraft:climate": {"temperature": 0.8}"#;

/// The 1.26.0 step inserts `village_type` for a vanilla biome's
/// override below 1.26.0, and says nothing.
#[test]
fn a_vanilla_biome_below_1_26_0_gets_a_synthesized_village_type() {
    let plains = loads(&biome("1.21.120", "minecraft:plains", CLIMATE), &context());
    assert_eq!(
        plains.components.get::<VillageType>().map(|v| v.kind),
        Some(VillageKind::Default)
    );
    assert!(synthesized(plains.value(), "minecraft:village_type"));
    assert!(plains.diagnostics().is_empty(), "nothing is reported");
}

#[test]
fn a_custom_biome_below_1_26_0_gets_no_village_type() {
    let custom = loads(&biome("1.21.120", "test:plains", CLIMATE), &context());
    assert!(custom.components.get::<VillageType>().is_none());
}

#[test]
fn a_vanilla_biome_of_1_26_0_gets_no_village_type() {
    let at_1_26_0 = loads(&biome("1.26.0", "minecraft:plains", CLIMATE), &context());
    assert!(at_1_26_0.components.get::<VillageType>().is_none());
}

/// The 1.26.0 step appends the tags vanilla moved into data after
/// the biome's own, skipping a tag already present (the game would repeat it).
#[test]
fn the_tags_vanilla_moved_into_data_are_appended_to_the_biome_s_own() {
    let swamp = loads(
        &biome(
            "1.21.110",
            "minecraft:swampland",
            r#""minecraft:tags": {"tags": ["swamp"]}"#,
        ),
        &context(),
    );
    assert_eq!(
        tags_of(swamp.value()),
        ["swamp", "slime", "swamp_water_huge_mushroom"]
    );
    let ocean = loads(
        &biome(
            "1.21.110",
            "minecraft:ocean",
            r#""minecraft:tags": {"tags": ["high_seas"]}"#,
        ),
        &context(),
    );
    assert_eq!(tags_of(ocean.value()), ["high_seas", "fast_fishing"]);
}

/// The step creates `minecraft:tags` when absent, synthesized.
#[test]
fn the_tags_component_is_synthesized_when_absent() {
    let mesa = loads(&biome("1.21.110", "minecraft:mesa", ""), &context());
    assert_eq!(tags_of(mesa.value()), ["surface_mineshaft"]);
    assert!(synthesized(mesa.value(), "minecraft:tags"));
}

/// The tag appends skip a tag already present (vanilla: "appends without
/// duplicate check"): vanilla would list `high_seas` twice.
#[test]
fn a_tag_already_present_is_not_appended_again() {
    let ocean = loads(
        &biome(
            "1.21.120",
            "minecraft:ocean",
            r#""minecraft:tags": {"tags": ["high_seas", "fast_fishing"]}"#,
        ),
        &context(),
    );
    assert_eq!(tags_of(ocean.value()), ["high_seas", "fast_fishing"]);
}

/// No step runs on a beta document, so nothing is synthesized in retail's beta overrides.
#[test]
fn nothing_is_synthesized_in_the_retail_beta_overrides() {
    for (name, text) in fixtures("retail_beta_overrides") {
        let beta = load_beta(&text, &base_game()).unwrap_or_else(|r| panic!("{name}: {r:#?}"));
        assert!(
            beta.components.iter().all(|e| !matches!(
                e,
                ComponentRef::Typed {
                    synthesized: true,
                    ..
                }
            )),
            "{name}"
        );
    }
}

/// A document of each struct, read as written and written back, upgrades to what the direct
/// parse gives.
#[test]
fn each_struct_s_document_upgrades_to_the_direct_parse() {
    for version in ["1.21.110", "1.21.120", "1.26.0", "1.26.30"] {
        let text = biome(
            version,
            "test:x",
            r#""minecraft:climate": {"temperature": 0.5}, "minecraft:tags": {"tags": ["a"]}"#,
        );
        let written =
            Biome::parse_as_written(&path(), text.as_bytes(), &context()).expect("parses");
        let json = written.to_json().expect("writes");
        let again =
            Biome::parse_as_written(&path(), json.as_bytes(), &context()).expect("reads back");
        let upgraded = history::upgrade(again, &context()).expect("upgrades");
        assert_eq!(
            upgraded.value(),
            loads(&text, &context()).value(),
            "{version}"
        );
    }
}

#[test]
fn a_beta_document_does_not_upgrade_to_a_biome() {
    let written =
        Biome::parse_as_written(&path(), empty_beta().as_bytes(), &base_game()).expect("parses");
    assert!(matches!(written.value(), BiomeHistory::Beta(_)));
    assert!(
        history::upgrade(written, &base_game()).is_err(),
        "a beta document is no Biome"
    );
}

/// A biome reads every member strictly, so a file's unknown member refuses it; one put in the
/// table of a document as written (an edit) is upgraded with its object, as a step moves it.
#[test]
fn upgrade_keeps_the_unknown_members_of_the_document_as_written() {
    let description = JsonPath::new()
        .child("minecraft:biome")
        .child("description");
    for version in ["1.21.110", "1.21.120", "1.26.0", "1.26.30"] {
        let text = biome(
            version,
            "test:x",
            r#""minecraft:climate": {"temperature": 0.5}"#,
        );
        let mut written =
            Biome::parse_as_written(&path(), text.as_bytes(), &context()).expect("parses");
        written
            .unknown_mut()
            .put(&description, "zz_description", Value::from(1i64));
        let expected = written.unknown().clone();
        let upgraded = history::upgrade(written, &context()).expect("upgrades");
        assert_eq!(
            upgraded.value(),
            loads(&text, &context()).value(),
            "{version}"
        );
        assert_eq!(upgraded.unknown(), &expected, "{version}");
    }
}
