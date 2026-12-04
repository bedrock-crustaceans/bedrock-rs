//! Reading a `minecraft:structure_set`: its placement and its entries.

use bedrock_addon_core::id::StructureSetId;
use bedrock_addon_family_jigsaw::{SpreadType, StructureSet};

use crate::common::{engine_document, load_fixture, loads_cleanly, located_errors, rejected};

#[test]
fn a_set_entry_without_a_namespace_is_skipped() {
    let jigsaw = load_fixture("set_entries");
    let set = jigsaw
        .structure_sets
        .get(&StructureSetId::from_static("demo:set"))
        .expect("loaded");
    let entries: Vec<&str> = set
        .structures
        .iter()
        .map(|e| e.structure.as_str())
        .collect();
    assert_eq!(entries, ["demo:missing"], "`missing` is skipped");
}

/// `…StructureSetJson_ProcessSet_HasExpectedValues` (-2, triangular) and
/// `…LoadDataDrivenStructureSet_CompareWithHardcodedSet_StructureSetsAreEqual` (-10, linear):
/// the trail ruins' set, spacing 34 and separation 8.
#[test]
fn the_parser_test_s_structure_sets_load() {
    for name in ["parser-2", "parser-10"] {
        let set = loads_cleanly::<StructureSet>(
            "worldgen/structure_sets/trail_ruins.json",
            &engine_document(name, "minecraft:structure_set"),
        );
        assert_eq!(
            (set.placement.spacing, set.placement.separation),
            (34, 8),
            "{name}"
        );
    }
}

#[test]
fn a_null_spread_type_rejects_the_set() {
    let set = r#"{"format_version": "1.21.20", "minecraft:structure_set": {"description": {"identifier": "demo:s"}, "placement": {"type": "minecraft:random_spread", "salt": 1, "separation": 4, "spacing": 12, "spread_type": null}, "structures": [{"structure": "demo:a", "weight": 1}]}}"#;
    let d = rejected::<StructureSet>("worldgen/structure_sets/s.json", set);
    assert_eq!(
        located_errors(&d),
        [(
            "core/invalid_type",
            "minecraft:structure_set/placement/spread_type".to_owned()
        )]
    );
}

#[test]
fn a_set_at_1_21_20_reads_its_placement() {
    let jigsaw = load_fixture("each_document_at_1_21_20");
    let set = jigsaw
        .structure_sets
        .get(&StructureSetId::from_static("demo:ruins"))
        .expect("the set");
    assert_eq!(set.placement.spacing, 12);
}

#[test]
fn the_vanilla_trail_ruins_set_reads_its_placement() {
    let jigsaw = load_fixture("vanilla_trail_ruins");
    let set = jigsaw
        .structure_sets
        .get(&StructureSetId::from_static("minecraft:trail_ruins"))
        .expect("the set");
    assert_eq!((set.placement.separation, set.placement.spacing), (8, 34));
    assert_eq!(set.placement.spread_type(), SpreadType::Triangular);
}
