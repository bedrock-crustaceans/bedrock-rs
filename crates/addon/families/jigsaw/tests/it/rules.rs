//! The findings the load of the jigsaw documents prints: the identifier checks, the spacing and
//! separation of a set, the pool checks of the group and the texts the load leaves to others.

use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Diagnostic, Kind, Severity};
use bedrock_addon_core::id::{JigsawStructureId, StructureSetId, TemplatePoolId};
use bedrock_addon_core::load::{BuiltIns, LoadOptions};
use bedrock_addon_family_jigsaw::codes as jigsaw_codes;
use bedrock_addon_family_jigsaw::{
    GenerationStep, HeightProvider, Jigsaw, JigsawStructure, StructureSet, VerticalAnchor,
};

use crate::common::{
    context, document, engine_document, group, group_with, load_fixture, loads, names, rejected,
};

#[test]
fn a_set_whose_spacing_is_not_above_twice_its_separation_is_not_registered() {
    let jigsaw = load_fixture("spacing_and_separation");
    assert!(
        !jigsaw
            .structure_sets
            .contains(&StructureSetId::from_static("minecraft:trail_ruins"))
    );
    assert!(
        jigsaw
            .structure_sets
            .contains(&StructureSetId::from_static("demo:ok"))
    );
}

#[test]
fn an_identifier_without_a_namespace_is_not_registered() {
    let jigsaw = load_fixture("identifier_without_namespace");
    assert_eq!(jigsaw.processors.rejected().len(), 1);
    assert_eq!(jigsaw.structures.rejected().len(), 1);
    assert_eq!(jigsaw.pools.rejected().len(), 1);
    assert_eq!(jigsaw.structure_sets.rejected().len(), 1);
}

/// Every template pool name of the built-in set.
struct BuiltInPools;

impl BuiltIns for BuiltInPools {
    fn contains(&self, kind: &'static str, id: &str) -> bool {
        kind == "template pool" && id == "minecraft:village/plains/houses"
    }
}

/// The game lowercases a pool name when it registers it and only asserts on a name already
/// registered, with no content-log line; the crate reports an information of its own.
#[test]
fn a_pool_name_collides_after_lowercasing_or_with_a_built_in() {
    let file = |name: &str, id: &str| {
        (
            format!("worldgen/template_pools/{name}.json"),
            document(
                "1.21.20",
                "minecraft:template_pool",
                &format!(r#"{{"description": {{"identifier": "{id}"}}, "elements": []}}"#),
            )
            .into_bytes(),
        )
    };
    let options = LoadOptions {
        built_ins: Some(Arc::new(BuiltInPools)),
        ..LoadOptions::default()
    };
    let jigsaw = group_with(
        &[
            file("a", "demo:Ruin"),
            file("b", "demo:ruin"),
            file("c", "minecraft:village/plains/houses"),
        ],
        &options,
    );
    let found: Vec<(String, String)> = jigsaw
        .diagnostics()
        .filter(|d| d.code.id() == "jigsaw/pool_name_registered")
        .map(|d| {
            assert_eq!(d.severity, Severity::Info);
            (
                d.location.path.as_ref().unwrap().as_str().to_owned(),
                d.code.to_string(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (
                "worldgen/template_pools/b.json".to_owned(),
                "Jigsaw pool name `demo:ruin` already registered".to_owned()
            ),
            (
                "worldgen/template_pools/c.json".to_owned(),
                "Jigsaw pool name `minecraft:village/plains/houses` already registered".to_owned()
            ),
        ]
    );
    assert_eq!(jigsaw.pools.len(), 3, "every pool stays loaded");
}

/// A structure set with `separation` and `spacing`.
fn spaced_set(separation: u16, spacing: u16) -> String {
    format!(
        r#"{{"description": {{"identifier": "minecraft:trail_ruins"}}, "placement": {{"type": "minecraft:random_spread", "salt": 1, "separation": {separation}, "spacing": {spacing}}}, "structures": [{{"structure": "minecraft:trail_ruins", "weight": 1}}]}}"#
    )
}

#[test]
fn a_spacing_of_twice_the_separation_is_refused() {
    // `cmp spacing, separation, lsl #1; b.ls`: spacing <= 2 x separation fails.
    let d = rejected::<StructureSet>(
        "worldgen/structure_sets/s.json",
        &document("1.21.20", "minecraft:structure_set", &spaced_set(4, 8)),
    );
    assert_eq!(names(&d, Severity::Error), ["jigsaw/spacing_separation"]);
    assert_eq!(
        d.iter()
            .find(|f| f.code.id() == "jigsaw/spacing_separation")
            .unwrap()
            .code
            .to_string(),
        "Invalid spacing and separation combination for structure set 'minecraft:trail_ruins'. Value 'separation' must be less than half of 'spacing'."
    );
}

#[test]
fn a_spacing_above_twice_the_separation_is_accepted() {
    let loaded = loads::<StructureSet>(
        "worldgen/structure_sets/s.json",
        &document("1.21.20", "minecraft:structure_set", &spaced_set(4, 9)),
    );
    assert!(
        loaded.diagnostics().is_empty(),
        "{:?}",
        loaded.diagnostics()
    );
}

#[test]
fn the_parser_test_s_set_with_too_much_separation_is_refused() {
    // The game's parser test for a set with too much separation (separation 4, spacing 7).
    let d = rejected::<StructureSet>(
        "worldgen/structure_sets/trail_ruins.json",
        &engine_document("parser-9", "minecraft:structure_set"),
    );
    let found: Vec<_> = d
        .iter()
        .filter(|f| f.code.id() == "jigsaw/spacing_separation")
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:structure_set/placement"
    );
    assert_eq!(
        found[0].code.to_string(),
        "Invalid spacing and separation combination for structure set 'minecraft:trail_ruins'. Value 'separation' must be less than half of 'spacing'."
    );
}

/// A minimal structure payload with `identifier`.
fn structure(identifier: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "step": "surface_structures", "start_pool": "demo:start", "max_depth": 1, "start_height": {{"type": "constant", "value": {{"absolute": 0}}}}}}"#
    )
}

/// The structure builder's text for an empty `start_pool`: the crate reports it as an
/// information and keeps the document.
#[test]
fn an_empty_start_pool_is_an_information() {
    let payload = structure("demo:a").replace(r#""demo:start""#, r#""""#);
    let loaded = loads::<JigsawStructure>(
        "worldgen/structures/a.json",
        &document("1.21.20", "minecraft:jigsaw", &payload),
    );
    let finding = loaded
        .diagnostics()
        .iter()
        .find(|d| d.code.id() == "jigsaw/start_pool_empty")
        .expect("the builder's text");
    assert_eq!(finding.severity, Severity::Info, "the document stays");
    assert_eq!(
        finding.code.to_string(),
        "[Jigsaw Structure Builder] start_pool is empty. Fill it in with a valid template pool e.g. minecraft:example/structure"
    );
}

#[test]
fn a_redefined_pool_element_is_an_information() {
    let jigsaw = load_fixture("element_redefinition");
    let found = jigsaw
        .diagnostics()
        .find(|d| d.code.id() == "jigsaw/element_redefined")
        .expect("the redefinition");
    assert_eq!(
        found.code.to_string(),
        "Redefinition of existing element with location 'test_path/test_structure'."
    );
    // The text is the crate's own (no 1.26.60 counterpart): a lint, Info.
    assert_eq!(found.severity, Severity::Info);
    assert!(
        jigsaw
            .pools
            .contains(&TemplatePoolId::from_static("test:pool_b"))
    );
}

#[test]
fn an_unknown_feature_is_no_load_finding() {
    // At load the element is kept without a finding; the text is the link pass's
    // (the family's unit tests pin it).
    let jigsaw = load_fixture("unknown_feature");
    assert_eq!(jigsaw.diagnostics().count(), 0);
}

#[test]
fn a_built_structure_s_max_depth_is_validated() {
    let mut structure = JigsawStructure::new(
        JigsawStructureId::from_static("demo:ruin"),
        GenerationStep::SurfaceStructures,
        TemplatePoolId::from_static("demo:start"),
        21,
        HeightProvider::Constant {
            value: VerticalAnchor::Absolute(0),
        },
    );
    let d = structure.validate(&context());
    assert!(
        d.iter().any(|f| f.code.id() == "core/invalid_value"),
        "{d:?}"
    );
    structure.max_depth = 20;
    assert!(structure.validate(&context()).is_empty());
}

/// A valid set payload of `id`, spacing `spacing`.
fn set(id: &str, spacing: u16) -> String {
    document(
        "1.21.20",
        "minecraft:structure_set",
        &format!(
            r#"{{"description": {{"identifier": "{id}"}}, "placement": {{"type": "minecraft:random_spread", "salt": 1, "separation": 4, "spacing": {spacing}}}, "structures": [{{"structure": "demo:a", "weight": 1}}]}}"#
        ),
    )
}

/// The group of one pack of sets, each a (file name, identifier, spacing).
fn sets(files: &[(&str, &str, u16)]) -> Jigsaw {
    let files: Vec<(String, Vec<u8>)> = files
        .iter()
        .map(|(path, id, spacing)| {
            (
                format!("worldgen/structure_sets/{path}.json"),
                set(id, *spacing).into_bytes(),
            )
        })
        .collect();
    group(&files)
}

/// The findings that the game's record of a set was refused.
fn already_registered(jigsaw: &Jigsaw) -> Vec<Diagnostic> {
    jigsaw
        .structure_sets
        .diagnostics()
        .filter(|f| f.code.is(&jigsaw_codes::SET_ALREADY_REGISTERED))
        .cloned()
        .collect()
}

#[test]
fn a_pack_s_trial_chambers_set_stays_and_the_game_s_record_is_refused() {
    let jigsaw = sets(&[
        ("chambers", "minecraft:trial_chambers", 34),
        ("mine", "demo:mine", 12),
    ]);
    let chambers = jigsaw
        .structure_sets
        .get(&StructureSetId::parse("minecraft:trial_chambers"))
        .expect("the pack's set is effective");
    assert_eq!(chambers.placement.spacing, 34);
    assert!(jigsaw.structure_sets.rejected().is_empty());
    let found = already_registered(&jigsaw);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(
        found[0].code.to_string(),
        "Structure set 'minecraft:trial_chambers' has already been registered"
    );
    assert_eq!(
        found[0]
            .location
            .path
            .as_ref()
            .map(bedrock_addon_core::pack_identity::PackPath::as_str),
        Some("worldgen/structure_sets/chambers.json")
    );
    assert_eq!(found[0].location.json_path.to_string(), "");
}

#[test]
fn two_files_of_one_set_identifier_in_a_pack_are_no_collision() {
    // Within one pack: the game's map of structure sets keeps the first.
    let jigsaw = sets(&[("a", "demo:ruins", 12), ("b", "demo:ruins", 20)]);
    assert!(already_registered(&jigsaw).is_empty());
    let ruins = jigsaw
        .structure_sets
        .get(&StructureSetId::parse("demo:ruins"))
        .map(|set| set.placement.spacing);
    assert_eq!(ruins, Some(12));
}

/// Loading fixture `name` raises no `UnresolvedReference` and none of `texts`, at any
/// severity.
#[track_caller]
fn no_load_finding(name: &str, texts: &[&str]) {
    let jigsaw = load_fixture(name);
    let found: Vec<(&'static str, String)> = jigsaw
        .diagnostics()
        .map(|d| (d.code.id(), d.code.to_string()))
        .collect();
    assert!(
        jigsaw
            .diagnostics()
            .all(|d| d.code.kind() != Kind::UnresolvedReference),
        "{name}: {found:?}"
    );
    assert!(
        found
            .iter()
            .all(|(_, text)| !texts.contains(&text.as_str())),
        "{name}: {found:?}"
    );
}

#[test]
fn a_template_s_jigsaw_block_is_no_load_finding() {
    // A template's jigsaw block is read when the structure is placed, by the
    // consumer; the pool that names the template loads without it.
    no_load_finding(
        "unknown_template",
        &[
            "Failed to map jigsaw structure final block: 'demo:nope'. There is no block registered with that name.",
            "[JIGSAW GENERATION FAILURE] Jigsaw block in structure [demo:missing] has an invalid \"Turns Into\" block: [demo:nope].",
        ],
    );
}

#[test]
fn the_start_pool_texts_are_no_load_findings() {
    // The start pool is drawn when the structure is placed, by the consumer; every document
    // of the fixture loads without these texts.
    no_load_finding(
        "start_pool_texts",
        &[
            "[[Jigsaw Structure]] couldn't be constructed, no pool named `demo:missing`",
            "[[Jigsaw Structure]] couldn't be constructed, pool `demo:empty` has no elements",
            "[[Jigsaw Structure]] Couldn't find anchor named `nope` in element pool 'demo:start'",
            "[[Jigsaw Structure]] Empty or non-existent pool: 'demo:missing'",
        ],
    );
}
