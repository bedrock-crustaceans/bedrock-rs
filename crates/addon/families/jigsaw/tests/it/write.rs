//! Writing the jigsaw documents back: `parse(write(parse(x))) == parse(x)` for every document
//! the fixtures load; vanilla's own files rewrite byte for byte; members the author left out
//! are never written.

use std::fmt::Debug;

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::{JigsawStructureId, TemplatePoolId};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::versioning::{Loaded, VersionStruct, load};
use bedrock_addon_family_jigsaw::history::MetadataFamily;
use bedrock_addon_family_jigsaw::{
    GenerationStep, HeightProvider, JigsawStructure, ProcessorList, StructureSet, TemplatePool,
    VerticalAnchor,
};
use bedrock_addon_json::{JsonSlice, Object, Value};

use crate::common::{self, engine_document, fixture_text, load_fixture};

/// Loads `path` of fixture `name`, writes it, reads the text back and requires the same value
/// and a stable rewrite; the written text.
fn round_trip<T: Content + Debug + PartialEq>(name: &str, path: &str) -> String {
    common::round_trip::<T>(path, &fixture_text(&format!("{name}/{path}")))
}

#[test]
fn every_fixture_document_round_trips() {
    round_trip::<JigsawStructure>("each_document_at_1_21_20", "worldgen/structures/ruin.json");
    round_trip::<TemplatePool>(
        "each_document_at_1_21_20",
        "worldgen/template_pools/ruin/start.json",
    );
    round_trip::<StructureSet>(
        "each_document_at_1_21_20",
        "worldgen/structure_sets/ruins.json",
    );
    round_trip::<ProcessorList>(
        "each_document_at_1_21_20",
        "worldgen/processors/ruin_rot.json",
    );
    round_trip::<JigsawStructure>("unknown_members", "worldgen/structures/ruin.json");
    round_trip::<TemplatePool>("unknown_members", "worldgen/template_pools/start.json");
    for name in ["a_integer", "b_horizontal", "c_both", "f_absent"] {
        round_trip::<JigsawStructure>(
            "max_distance_forms",
            &format!("worldgen/structures/{name}.json"),
        );
    }
    for name in ["a_rule", "b_protected", "c_ignore", "d_capped"] {
        round_trip::<ProcessorList>(
            "processor_types",
            &format!("worldgen/processors/{name}.json"),
        );
    }
    round_trip::<ProcessorList>("predicates", "worldgen/processors/a_predicates.json");
    round_trip::<TemplatePool>("pool_elements", "worldgen/template_pools/a_single.json");
    round_trip::<TemplatePool>("pool_elements", "worldgen/template_pools/b_feature.json");
    round_trip::<JigsawStructure>("pool_alias_forms", "worldgen/structures/a_untagged.json");
    round_trip::<JigsawStructure>("pool_alias_forms", "worldgen/structures/b_typed.json");
    round_trip::<TemplatePool>("trailing_commas", "worldgen/template_pools/pool.json");
}

#[test]
fn the_vanilla_trail_ruins_structure_and_processor_list_round_trip() {
    // The vanilla trail-ruins inputs (BDS 1.26.36.1 `vanilla_1.19.80/worldgen`, with the
    // unit tests' members). The structure and the processor list round-trip at the value level
    // only: vanilla's files write `max_distance_from_center` before `start_height`, `limit`
    // before `delegate` and `output_state` before `block_entity_modifier`, and the writer keeps
    // the bind order.
    round_trip::<JigsawStructure>(
        "vanilla_trail_ruins",
        "worldgen/structures/trail_ruins.json",
    );
    round_trip::<ProcessorList>(
        "vanilla_trail_ruins",
        "worldgen/processors/trail_ruins_roads_archaeology.json",
    );
}

#[test]
fn vanilla_set_and_pool_rewrite_byte_for_byte() {
    for (path, written) in [
        (
            "worldgen/structure_sets/trail_ruins.json",
            round_trip::<StructureSet>(
                "vanilla_trail_ruins",
                "worldgen/structure_sets/trail_ruins.json",
            ),
        ),
        (
            "worldgen/template_pools/trail_ruins/tower.json",
            round_trip::<TemplatePool>(
                "vanilla_trail_ruins",
                "worldgen/template_pools/trail_ruins/tower.json",
            ),
        ),
    ] {
        let original = fixture_text(&format!("vanilla_trail_ruins/{path}"));
        assert_eq!(written, original, "{path}");
    }
}

/// The engine's inputs that load: each written, read back equal and written the same again.
#[test]
fn the_engine_s_inputs_round_trip() {
    const STRUCTURE: &str = "worldgen/structures/trail_ruins.json";
    common::round_trip::<TemplatePool>(
        "worldgen/template_pools/feature_pool_structure.json",
        &engine_document("parser-1", "minecraft:template_pool"),
    );
    for name in ["parser-2", "parser-10"] {
        common::round_trip::<StructureSet>(
            "worldgen/structure_sets/trail_ruins.json",
            &engine_document(name, "minecraft:structure_set"),
        );
    }
    for name in [
        "parser-3", "parser-4", "parser-5", "parser-7", "parser-8", "case-2", "case-3", "case-4",
    ] {
        common::round_trip::<JigsawStructure>(
            STRUCTURE,
            &engine_document(name, "minecraft:jigsaw"),
        );
    }
}

#[test]
fn an_on_placed_callback_is_written_back() {
    let written = common::round_trip::<JigsawStructure>(
        "worldgen/structures/a.json",
        &engine_document("parser-7", "minecraft:jigsaw"),
    );
    assert!(
        written.contains(r#""on_placed": "test:on_trail_ruins_placed""#),
        "{written}"
    );
}

#[test]
fn an_absent_on_placed_is_not_written() {
    let text = engine_document("parser-7", "minecraft:jigsaw")
        .replace(r#""on_placed": "test:on_trail_ruins_placed","#, "");
    let written = common::round_trip::<JigsawStructure>("worldgen/structures/a.json", &text);
    assert!(!written.contains("on_placed"), "{written}");
    assert!(!written.contains("minecraft:no_op"), "{written}");
}

#[test]
fn a_metadata_file_is_written_back_byte_for_byte() {
    let jigsaw = load_fixture("metadata_1_21_50");
    let file = jigsaw
        .metadata
        .get(&PackPath::new("worldgen/metadata/a.dat").unwrap())
        .expect("the metadata file");
    let mut bytes = vec![7];
    bytes.extend_from_slice(b"1.21.50");
    bytes.extend_from_slice(&[1, 2, 3]);
    assert_eq!(file.to_bytes(), bytes);
}

#[test]
fn members_left_out_are_not_written() {
    let structure = JigsawStructure::new(
        JigsawStructureId::from_static("demo:ruin"),
        GenerationStep::SurfaceStructures,
        TemplatePoolId::from_static("demo:start"),
        3,
        HeightProvider::Constant {
            value: VerticalAnchor::AboveBottom(5),
        },
    );
    assert_eq!(
        structure.to_json().unwrap(),
        r#"{
  "format_version": "1.21.20",
  "minecraft:jigsaw": {
    "description": {
      "identifier": "demo:ruin"
    },
    "step": "surface_structures",
    "start_pool": "demo:start",
    "max_depth": 3,
    "start_height": {
      "type": "constant",
      "value": {
        "above_bottom": 5
      }
    }
  }
}
"#
    );
    let pool = TemplatePool::new(TemplatePoolId::from_static("demo:start"));
    assert_eq!(
        pool.to_json().unwrap(),
        "{\n  \"format_version\": \"1.21.20\",\n  \"minecraft:template_pool\": {\n    \"description\": {\n      \"identifier\": \"demo:start\"\n    },\n    \"elements\": []\n  }\n}\n"
    );
}

#[test]
fn a_metadata_entry_s_unknown_members_are_written_back() {
    for version in ["1.21.50", "1.21.80"] {
        let text = common::metadata_with_unknown_members(version);
        let outcome = load::<MetadataFamily>(JsonSlice::new(&text), &LoadContext::detached());
        let Some(Loaded::Stable(registry)) = outcome.value else {
            panic!("{version}: {:#?}", outcome.diagnostics);
        };
        let _ = &registry.metadata["42"];
        let unknown = outcome.diagnostics.unknown();
        let payload = VersionStruct::write(&registry).unwrap();
        // With the unknown members the load kept, at their objects below the payload key.
        let mut root = Object::new();
        root.insert("minecraft:jigsaw_structure_metadata", payload);
        let mut root = Value::from(root);
        assert!(bedrock_addon_core::document::merge_unknown(&mut root, unknown).is_empty());
        let written = bedrock_addon_json::to_text(&root).unwrap();
        assert!(
            written.contains("\"demo_entry\": 1") && written.contains("\"demo_marker\": true"),
            "{version}: {written}"
        );
    }
}
