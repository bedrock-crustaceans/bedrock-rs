//! Reading a `minecraft:template_pool`: its elements, their forms and defaults, and the input
//! that is refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::TemplatePoolId;
use bedrock_addon_family_jigsaw::{PoolElement, Projection, TemplatePool};

use crate::common::{
    document, engine_document, load_fixture, loads, loads_cleanly, located_errors, names, rejected,
};

/// A pool identifier literal.
fn pool(id: &'static str) -> TemplatePoolId {
    TemplatePoolId::from_static(id)
}

#[test]
fn pool_elements_read_their_forms_and_defaults() {
    let jigsaw = load_fixture("pool_elements");
    let single = jigsaw.pools.get(&pool("demo:single")).expect("loaded");
    assert_eq!(single.elements[0].element.processors(), None);
    assert_eq!(
        single.elements[0].element.projection(),
        Some(Projection::Rigid)
    );
    let feature = jigsaw.pools.get(&pool("demo:feature")).expect("loaded");
    assert!(matches!(
        &feature.elements[0].element,
        PoolElement::Feature { feature, .. } if feature.as_str() == "minecraft:oak_tree_feature"
    ));
}

#[test]
fn trailing_commas_are_accepted() {
    let jigsaw = load_fixture("trailing_commas");
    let p = jigsaw.pools.get(&pool("test:pool")).expect("loaded");
    assert_eq!(p.elements[0].weight(), 1);
}

#[test]
fn a_file_reference_holds_at_most_256_bytes() {
    let long = "a".repeat(257);
    let pool = format!(
        r#"{{"description": {{"identifier": "demo:p"}}, "elements": [{{"element": {{"element_type": "minecraft:single_pool_element", "location": "{long}"}}}}]}}"#
    );
    let d = rejected::<TemplatePool>(
        "worldgen/template_pools/p.json",
        &document("1.21.20", "minecraft:template_pool", &pool),
    );
    assert_eq!(
        names(&d, Severity::Error),
        ["core/invalid_value", "jigsaw/pool_failed"]
    );
    let ok = pool.replace(&long, &"a".repeat(256));
    loads::<TemplatePool>(
        "worldgen/template_pools/p.json",
        &document("1.21.20", "minecraft:template_pool", &ok),
    );
}

#[test]
fn a_null_fallback_rejects_the_pool() {
    let pool = r#"{"format_version": "1.21.20", "minecraft:template_pool": {"description": {"identifier": "demo:p"}, "elements": [], "fallback": null}}"#;
    let d = rejected::<TemplatePool>("worldgen/template_pools/p.json", pool);
    assert_eq!(
        located_errors(&d),
        [(
            "core/invalid_type",
            "minecraft:template_pool/fallback".to_owned()
        )]
    );
}

#[test]
fn an_element_weight_beyond_a_byte_rejects_the_pool() {
    // `weight` is a u8, the storage type's integer range.
    let pool = r#"{"description": {"identifier": "demo:p"}, "elements": [{"element": {"element_type": "minecraft:empty_pool_element"}, "weight": 300}]}"#;
    let d = rejected::<TemplatePool>(
        "worldgen/template_pools/p.json",
        &document("1.21.20", "minecraft:template_pool", pool),
    );
    assert_eq!(
        names(&d, Severity::Error),
        ["core/invalid_type", "jigsaw/pool_failed"]
    );
}

#[test]
fn a_pool_at_1_21_20_reads_its_elements() {
    let jigsaw = load_fixture("each_document_at_1_21_20");
    let start = jigsaw
        .pools
        .get(&pool("demo:ruin/start"))
        .expect("the pool");
    assert!(matches!(
        &start.elements[0].element,
        PoolElement::Single { location, .. } if location.as_str() == "ruin/start"
    ));
}

#[test]
fn the_vanilla_trail_ruins_pool_reads_its_elements_and_defaults() {
    let jigsaw = load_fixture("vanilla_trail_ruins");
    let tower = jigsaw
        .pools
        .get(&pool("minecraft:trail_ruins/tower"))
        .expect("the pool");
    assert_eq!(tower.fallback().as_str(), "minecraft:fallback");
    assert_eq!(tower.elements.len(), 2);
    assert_eq!(tower.elements[1].weight(), 1);
    assert_eq!(tower.elements[1].element.processors(), None);
    assert_eq!(
        tower.elements[1].element.projection(),
        Some(Projection::Rigid)
    );
}

/// `…TemplatePoolJsonWithFeaturePoolElement_Parse_Succeeds` (parser-1, with
/// its trailing commas, which the game's reader takes).
#[test]
fn the_parser_test_s_feature_pool_parses() {
    loads_cleanly::<TemplatePool>(
        "worldgen/template_pools/feature_pool_structure.json",
        &engine_document("parser-1", "minecraft:template_pool"),
    );
}
