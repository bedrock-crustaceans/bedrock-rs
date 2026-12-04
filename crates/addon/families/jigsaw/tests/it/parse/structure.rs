//! Reading a `minecraft:jigsaw` structure: its members, their forms and defaults, and the input
//! that is refused.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::id::JigsawStructureId;
use bedrock_addon_core::shared::Filter;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_jigsaw::{
    GenerationStep, HeightProvider, HeightmapProjection, JigsawStructure, LiquidSettings,
    MaxDistanceFromCenter, PoolAlias, TerrainAdaptation, VerticalAnchor,
};

use crate::common::{
    document, engine_document, load, load_fixture, loads, loads_cleanly, located_errors, names,
    rejected,
};

/// An engine payload in a 1.21.20 structure document.
fn engine_structure(name: &str) -> String {
    engine_document(name, "minecraft:jigsaw")
}

/// A structure identifier literal.
fn structure_id(id: &'static str) -> JigsawStructureId {
    JigsawStructureId::from_static(id)
}

/// A structure payload with `extra` members added (JSON text after the required ones).
fn structure(extra: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "demo:a"}}, "step": "lakes", "start_pool": "demo:p", "max_depth": 1, "start_height": {{"type": "constant", "value": {{"absolute": 0}}}}{extra}}}"#
    )
}

/// The path every structure here is loaded at.
const PATH: &str = "worldgen/structures/a.json";

/// The code names of the errors.
fn errors(d: &Diagnostics) -> Vec<&'static str> {
    names(d, Severity::Error)
}

/// The finding of `d` with `code`, and its JSON path.
fn at(d: &Diagnostics, code: &str) -> String {
    d.iter()
        .find(|f| f.code.id() == code)
        .unwrap_or_else(|| panic!("no {code}: {d:?}"))
        .location
        .json_path
        .to_string()
}

#[test]
fn max_distance_from_center_is_a_number_or_an_object() {
    let jigsaw = load_fixture("max_distance_forms");
    let distance = |id| {
        jigsaw
            .structures
            .get(&structure_id(id))
            .expect("loaded")
            .max_distance_from_center()
    };
    assert_eq!(distance("demo:a_integer"), (7, i32::MAX));
    assert_eq!(distance("demo:b_horizontal"), (7, i32::MAX));
    assert_eq!(distance("demo:c_both"), (7, 7));
    assert_eq!(distance("demo:f_absent"), (80, i32::MAX));
}

#[test]
fn max_depth_is_required_and_at_most_20() {
    let jigsaw = load_fixture("max_depth");
    let deep = jigsaw
        .structures
        .get(&structure_id("demo:deep"))
        .expect("max_depth 20 loads");
    assert_eq!(deep.max_depth, 20);
}

#[test]
fn pool_aliases_read_with_and_without_a_type_tag() {
    let jigsaw = load_fixture("pool_alias_forms");
    for id in ["demo:untagged", "demo:typed"] {
        let s = jigsaw.structures.get(&structure_id(id)).expect("loaded");
        let aliases = s.pool_aliases();
        assert!(matches!(aliases[0], PoolAlias::Direct { .. }), "{id}");
        assert!(matches!(aliases[1], PoolAlias::Random { .. }), "{id}");
        assert!(matches!(aliases[2], PoolAlias::RandomGroup { .. }), "{id}");
    }
}

#[test]
fn a_structure_reads_its_start_jigsaw_name() {
    let jigsaw = load_fixture("start_pool_texts");
    let c = jigsaw
        .structures
        .get(&structure_id("demo:c"))
        .expect("loaded");
    assert_eq!(c.start_jigsaw_name(), "nope");
}

#[test]
fn an_unknown_enum_name_rejects_the_structure() {
    let cases = [
        (
            structure("").replace(r#""lakes""#, r#""nope""#),
            "minecraft:jigsaw/step",
        ),
        (
            structure(r#", "terrain_adaptation": "Bury""#),
            "minecraft:jigsaw/terrain_adaptation",
        ),
        (
            structure(r#", "heightmap_projection": "surface""#),
            "minecraft:jigsaw/heightmap_projection",
        ),
        (
            structure(r#", "liquid_settings": "none""#),
            "minecraft:jigsaw/liquid_settings",
        ),
        (
            structure("").replace(r#""constant""#, r#""exponential""#),
            "minecraft:jigsaw/start_height",
        ),
    ];
    for (payload, path) in cases {
        let d =
            rejected::<JigsawStructure>(PATH, &document("1.21.20", "minecraft:jigsaw", &payload));
        assert_eq!(
            errors(&d),
            ["core/invalid_enum_value", "jigsaw/structure_failed"],
            "{path}"
        );
        assert_eq!(at(&d, "core/invalid_enum_value"), path);
    }
}

#[test]
fn a_member_of_the_wrong_json_type_rejects_the_structure() {
    for (extra, path) in [
        (
            r#", "dimension_padding": "7""#,
            "minecraft:jigsaw/dimension_padding",
        ),
        (
            r#", "max_distance_from_center": 7.5"#,
            "minecraft:jigsaw/max_distance_from_center",
        ),
        (
            r#", "start_jigsaw_name": 3"#,
            "minecraft:jigsaw/start_jigsaw_name",
        ),
    ] {
        let d = rejected::<JigsawStructure>(
            PATH,
            &document("1.21.20", "minecraft:jigsaw", &structure(extra)),
        );
        assert_eq!(
            errors(&d),
            ["core/invalid_type", "jigsaw/structure_failed"],
            "{extra}"
        );
        assert_eq!(at(&d, "core/invalid_type"), path);
    }
    let d = rejected::<JigsawStructure>(
        PATH,
        &document(
            "1.21.20",
            "minecraft:jigsaw",
            &structure("").replace(r#""max_depth": 1"#, r#""max_depth": "1""#),
        ),
    );
    assert_eq!(errors(&d), ["core/invalid_type", "jigsaw/structure_failed"]);
}

#[test]
fn an_anchor_beyond_an_i16_rejects_the_structure() {
    // An anchor is an i16, the storage type's integer range.
    let d = rejected::<JigsawStructure>(
        PATH,
        &document(
            "1.21.20",
            "minecraft:jigsaw",
            &structure("").replace(r#""absolute": 0"#, r#""absolute": 40000"#),
        ),
    );
    assert_eq!(errors(&d), ["core/invalid_type", "jigsaw/structure_failed"]);
}

#[test]
fn a_missing_required_member_rejects_the_structure() {
    for (payload, path) in [
        (
            structure("").replace(r#""step": "lakes", "#, ""),
            "minecraft:jigsaw/step",
        ),
        (
            structure("").replace(r#""start_pool": "demo:p", "#, ""),
            "minecraft:jigsaw/start_pool",
        ),
        (
            structure(r#", "pool_aliases": [{"alias": "x"}]"#),
            "minecraft:jigsaw/pool_aliases/0/target",
        ),
    ] {
        let d =
            rejected::<JigsawStructure>(PATH, &document("1.21.20", "minecraft:jigsaw", &payload));
        assert_eq!(
            errors(&d),
            ["core/missing_required_field", "jigsaw/structure_failed"],
            "{path}"
        );
        assert_eq!(at(&d, "core/missing_required_field"), path);
    }
}

#[test]
fn a_null_optional_member_of_a_structure_rejects_it() {
    for member in [
        "start_jigsaw_name",
        "terrain_adaptation",
        "heightmap_projection",
        "pool_aliases",
        "liquid_settings",
        "biome_filters",
    ] {
        let text = format!(
            r#"{{"format_version": "1.21.20", "minecraft:jigsaw": {}}}"#,
            structure(&format!(r#", "{member}": null"#))
        );
        let d = rejected::<JigsawStructure>(PATH, &text);
        assert_eq!(
            located_errors(&d),
            [("core/invalid_type", format!("minecraft:jigsaw/{member}"))],
            "{member}"
        );
    }
}

#[test]
fn the_parser_test_s_structure_reads_its_on_placed_callback() {
    // The game's own parser test for a jigsaw structure.
    let text = engine_structure("parser-7");
    let loaded = loads::<JigsawStructure>(PATH, &text);
    assert_eq!(
        loaded.on_placed,
        Some("test:on_trail_ruins_placed".to_owned())
    );
    assert_eq!(loaded.on_placed(), "test:on_trail_ruins_placed");
    assert_eq!(loaded.max_depth, 7);
    assert!(
        loaded.diagnostics().is_empty(),
        "{:#?}",
        loaded.diagnostics()
    );
}

#[test]
fn the_unit_test_library_s_structure_reads_its_on_placed_callback() {
    let text = engine_structure("case-4");
    let loaded = loads::<JigsawStructure>(PATH, &text);
    assert_eq!(loaded.on_placed(), "test:on_jigsaw_placed");
    assert_eq!(loaded.start_jigsaw_name(), "test_start_block");
    assert!(
        loaded.diagnostics().is_empty(),
        "{:#?}",
        loaded.diagnostics()
    );
}

#[test]
fn an_absent_on_placed_is_the_empty_name() {
    let text =
        engine_structure("parser-7").replace(r#""on_placed": "test:on_trail_ruins_placed","#, "");
    let loaded = loads::<JigsawStructure>(PATH, &text);
    assert_eq!(loaded.on_placed, None);
    assert_eq!(loaded.on_placed(), "");
    assert!(
        loaded.diagnostics().is_empty(),
        "{:#?}",
        loaded.diagnostics()
    );
}

#[test]
fn on_placed_null_or_not_a_string_rejects_the_structure() {
    for value in ["null", "3", "true", r#"["a:b"]"#] {
        let text = engine_structure("parser-7").replace(
            r#""on_placed": "test:on_trail_ruins_placed""#,
            &format!(r#""on_placed": {value}"#),
        );
        let d = rejected::<JigsawStructure>(PATH, &text);
        let at: Vec<(String, String)> = d
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .filter(|f| f.code.id() != "jigsaw/structure_failed")
            .map(|f| (f.code.id().to_owned(), f.location.json_path.to_string()))
            .collect();
        // An array is reported at its first element (a wrong type below a string member is the
        // member's error).
        assert_eq!(at.len(), 1, "{value}: {at:?}");
        assert_eq!(at[0].0, "core/invalid_type", "{value}");
        assert!(
            at[0].1.starts_with("minecraft:jigsaw/on_placed"),
            "{value}: {}",
            at[0].1
        );
    }
}

#[test]
fn any_on_placed_name_loads_unchecked() {
    for name in ["", "x", "minecraft:no_op", "not a namespaced name"] {
        let text = engine_structure("parser-7").replace("test:on_trail_ruins_placed", name);
        let loaded = loads::<JigsawStructure>(PATH, &text);
        assert_eq!(loaded.on_placed(), name);
        assert!(loaded.diagnostics().is_empty());
    }
}

/// The three `max_distance_from_center` forms of the `…ProcessJigsawStructure_HasExpectedValues`
/// tests: an object with the horizontal distance only (-3), with both (-4), and a number (-5).
#[test]
fn the_parser_test_s_max_distance_forms_load() {
    let horizontal = loads_cleanly::<JigsawStructure>(PATH, &engine_structure("parser-3"));
    assert!(matches!(
        horizontal.max_distance_from_center,
        Some(MaxDistanceFromCenter::Object { .. })
    ));
    let both = loads_cleanly::<JigsawStructure>(PATH, &engine_structure("parser-4"));
    assert!(matches!(
        both.max_distance_from_center,
        Some(MaxDistanceFromCenter::Object { .. })
    ));
    let number = loads_cleanly::<JigsawStructure>(PATH, &engine_structure("parser-5"));
    assert_eq!(
        number.max_distance_from_center,
        Some(MaxDistanceFromCenter::Horizontal(7))
    );
}

/// `…LoadDataDrivenJigsaw_CompareWithHardcodedJigsaw_JigsawStructuresAreEqual` (-8): the trail
/// ruins loads.
#[test]
fn the_parser_test_s_trail_ruins_loads() {
    let ruins = loads_cleanly::<JigsawStructure>(PATH, &engine_structure("parser-8"));
    assert_eq!(ruins.max_depth, 7);
}

/// The unit-test library's structures (owning tests not traced) case-2 and -3 load.
#[test]
fn the_unit_test_library_s_structures_load() {
    for name in ["case-2", "case-3"] {
        loads_cleanly::<JigsawStructure>(PATH, &engine_structure(name));
    }
}

/// The unit-test library's case-1, whose `max_depth` 21 is above the bound range {0, 20}
/// (`v1_21_20` `Contents`, unchanged in 1.26.60), is refused at it.
#[test]
fn the_unit_test_library_s_structure_with_a_max_depth_of_21_is_refused() {
    let refused = load::<JigsawStructure>(PATH, &engine_structure("case-1")).expect_err("refused");
    let errors: Vec<(&'static str, Severity, String)> = refused
        .diagnostics
        .iter()
        .filter(|f| f.severity >= Severity::Warning)
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    assert!(
        errors.iter().any(|e| e.0 == "core/invalid_value"
            && e.1 == Severity::Error
            && e.2 == "minecraft:jigsaw/max_depth"),
        "{errors:?}"
    );
}

#[test]
fn a_structure_at_1_21_20_reads_its_members() {
    let jigsaw = load_fixture("each_document_at_1_21_20");
    let ruin = jigsaw
        .structures
        .get(&structure_id("demo:ruin"))
        .expect("the structure");
    assert_eq!(ruin.step, GenerationStep::SurfaceStructures);
    assert_eq!(ruin.max_depth, 4);
    assert!(matches!(
        ruin.start_height,
        HeightProvider::Constant {
            value: VerticalAnchor::Absolute(a),
            ..
        } if a == 0
    ));
    assert_eq!(
        ruin.version().parsed_as,
        FormatVersion::new(1, 21, 20),
        "the only struct"
    );
}

#[test]
fn the_vanilla_trail_ruins_structure_reads_its_members_and_defaults() {
    let jigsaw = load_fixture("vanilla_trail_ruins");
    let trail = jigsaw
        .structures
        .get(&structure_id("minecraft:trail_ruins"))
        .expect("the trail ruins");
    assert_eq!(trail.terrain_adaptation(), TerrainAdaptation::Bury);
    assert_eq!(
        trail.heightmap_projection(),
        HeightmapProjection::WorldSurface
    );
    assert_eq!(trail.liquid_settings(), LiquidSettings::IgnoreWaterlogging);
    assert!(matches!(trail.biome_filters, Some(Filter::List(ref list)) if list.len() == 1));
    // Defaults the document leaves out.
    assert_eq!(trail.start_jigsaw_name(), "");
    assert_eq!(trail.dimension_padding(), (0, 0));
    assert!(trail.pool_aliases().is_empty());
    assert_eq!(trail.max_distance_from_center(), (80, 80));
}
