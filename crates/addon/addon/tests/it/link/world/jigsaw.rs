//! The references between the jigsaw documents: the template pools, processor lists and jigsaw
//! structures they name, and the feature of a pool element. The jigsaw block a structure starts
//! at and the block tags of a processor are the game's when it generates the structure:
//! nothing checks them.

#![allow(unused_imports, reason = "which tests compile depends on the features")]
#![allow(dead_code, reason = "which tests compile depends on the features")]

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with, stacks};
use super::common::{Said, finding, said, tells_no_reference, texts};

pub(super) const POOL: &str = "worldgen/template_pools/pool.json";

const STRUCTURE: &str = "worldgen/structures/ruin.json";

const SET: &str = "worldgen/structure_sets/ruins.json";

pub(super) const PROCESSORS: &str = "worldgen/processors/weather.json";

/// A jigsaw reference the game's registry logs as an error, of the code `code`.
fn jigsaw_error(code: &'static str, file: &str, path: &str, kind: &'static str, id: &str) -> Said {
    finding(code, Severity::Error, file, path, kind, id)
}

fn missing_asset_error(file: &str, path: &str, kind: &'static str, id: &str) -> Said {
    jigsaw_error("jigsaw/missing_asset", file, path, kind, id)
}

pub(super) fn block_missing_error(file: &str, path: &str, kind: &'static str, id: &str) -> Said {
    jigsaw_error("jigsaw/block_missing", file, path, kind, id)
}

pub(super) fn invalid_asset_path_error(
    file: &str,
    path: &str,
    kind: &'static str,
    id: &str,
) -> Said {
    jigsaw_error("jigsaw/invalid_asset_path", file, path, kind, id)
}

pub(super) fn structure_missing_info(file: &str, path: &str, kind: &'static str, id: &str) -> Said {
    finding(
        "jigsaw/structure_missing",
        Severity::Info,
        file,
        path,
        kind,
        id,
    )
}

fn feature_missing_info(file: &str, path: &str, kind: &'static str, id: &str) -> Said {
    finding(
        "jigsaw/feature_missing",
        Severity::Info,
        file,
        path,
        kind,
        id,
    )
}

/// A template pool `id` with `members` after its description and the elements `elements`.
pub(super) fn pool(id: &str, members: &str, elements: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.20", "minecraft:template_pool": {{"description": {{"identifier": "{id}"}}{members}, "elements": [{elements}]}}}}"#
    )
}

/// A jigsaw structure `id` that starts in `start_pool`, with `members` after it.
fn structure(id: &str, start_pool: &str, members: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.20", "minecraft:jigsaw": {{"description": {{"identifier": "{id}"}}, "step": "surface_structures", "start_pool": "{start_pool}", "max_depth": 4, "start_height": {{"type": "constant", "value": {{"absolute": 0}}}}{members}}}}}"#
    )
}

/// A structure set `demo:ruins` that places `structure`.
fn set(structure: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.20", "minecraft:structure_set": {{"description": {{"identifier": "demo:ruins"}}, "placement": {{"type": "minecraft:random_spread", "salt": 1, "separation": 8, "spacing": 34, "spread_type": "triangular"}}, "structures": [{{"structure": "{structure}", "weight": 1}}]}}}}"#
    )
}

/// A processor list `demo:weather` with the processors `processors`.
pub(super) fn processors(processors: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.20", "minecraft:processor_list": {{"description": {{"identifier": "demo:weather"}}, "processors": [{processors}]}}}}"#
    )
}

/// A feature pool element.
fn feature_element(feature: &str) -> String {
    format!(
        r#"{{"element": {{"element_type": "minecraft:feature_pool_element", "feature": "{feature}"}}}}"#
    )
}

#[test]
fn a_pool_a_pack_defines_or_the_game_has_resolves() {
    let start = pool("demo:start", r#", "fallback": "demo:end""#, "");
    let end = pool("demo:end", r#", "fallback": "minecraft:empty""#, "");
    let ruin = structure(
        "demo:ruin",
        "demo:start",
        r#", "pool_aliases": [{"alias": "demo:a", "target": "demo:end"}, {"alias": "demo:b", "targets": [{"weight": 1, "data": "demo:start"}]}, {"groups": [{"weight": 1, "data": [{"alias": "demo:c", "target": "demo:end"}]}]}]"#,
    );
    let found = link(
        &[
            ("worldgen/template_pools/start.json", start.as_str()),
            ("worldgen/template_pools/end.json", end.as_str()),
            (STRUCTURE, ruin.as_str()),
        ],
        &[],
    );
    assert_eq!(said(&found, &["template pool"]), []);
}

#[test]
fn a_host_answers_for_a_pool_of_the_game() {
    let ruin = structure("demo:ruin", "minecraft:village/plains/town_centers", "");
    let found = link_with(
        &[(STRUCTURE, ruin.as_str())],
        &[],
        hosted(&[("template pool", "minecraft:village/plains/town_centers")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["template pool"]), []);
}

#[test]
fn a_pool_nothing_defines_is_an_error_at_each_member() {
    let start = pool("demo:start", r#", "fallback": "demo:gone""#, "");
    let ruin = structure(
        "demo:ruin",
        "demo:nowhere",
        r#", "pool_aliases": [{"alias": "demo:a", "target": "demo:t"}, {"alias": "demo:b", "targets": [{"weight": 1, "data": "demo:start"}, {"weight": 1, "data": "demo:u"}]}, {"groups": [{"weight": 1, "data": [{"alias": "demo:c", "target": "demo:v"}]}]}]"#,
    );
    let found = link(&[(POOL, start.as_str()), (STRUCTURE, ruin.as_str())], &[]);
    let jigsaw = |member: &str| format!("minecraft:jigsaw/{member}");
    assert_eq!(
        said(&found, &["template pool"]),
        [
            missing_asset_error(
                STRUCTURE,
                &jigsaw("start_pool"),
                "template pool",
                "demo:nowhere"
            ),
            missing_asset_error(
                STRUCTURE,
                &jigsaw("pool_aliases/0/target"),
                "template pool",
                "demo:t"
            ),
            missing_asset_error(
                STRUCTURE,
                &jigsaw("pool_aliases/1/targets/1/data"),
                "template pool",
                "demo:u"
            ),
            missing_asset_error(
                STRUCTURE,
                &jigsaw("pool_aliases/2/groups/0/data/0/target"),
                "template pool",
                "demo:v"
            ),
            missing_asset_error(
                POOL,
                "minecraft:template_pool/fallback",
                "template pool",
                "demo:gone"
            ),
        ]
    );
    assert_eq!(
        texts(&found, "template pool")[0],
        "-> start_pool:  Missing referenced asset demo:nowhere"
    );
}

/// A pool whose elements name the processor lists `demo:weather`, the empty name,
/// `demo:gone` and `minecraft:mossify`.
fn pool_naming_processor_lists() -> String {
    let element = |list: &str| {
        format!(
            r#"{{"element": {{"element_type": "minecraft:single_pool_element", "location": "demo:hall", "processors": "{list}"}}}}"#
        )
    };
    let elements = [
        element("demo:weather"),
        element(""),
        element("demo:gone"),
        element("minecraft:mossify"),
    ]
    .join(", ");
    pool("demo:start", "", &elements)
}

/// The JSON path of the processor list of element `index` of a pool.
fn processors_of_element(index: usize) -> String {
    format!("minecraft:template_pool/elements/{index}/element/processors")
}

/// A list the pack defines resolves and the empty name names none.
#[test]
fn a_processor_list_nothing_defines_is_an_error_at_its_element() {
    let (start, weather) = (pool_naming_processor_lists(), processors(""));
    let found = link(
        &[(POOL, start.as_str()), (PROCESSORS, weather.as_str())],
        &[],
    );
    assert_eq!(
        said(&found, &["processor list"]),
        [
            missing_asset_error(
                POOL,
                &processors_of_element(2),
                "processor list",
                "demo:gone"
            ),
            missing_asset_error(
                POOL,
                &processors_of_element(3),
                "processor list",
                "minecraft:mossify"
            ),
        ]
    );
    assert_eq!(
        texts(&found, "processor list")[0],
        "-> elements[2] -> element -> processors:  Missing referenced asset demo:gone"
    );
}

#[test]
fn a_host_answers_for_a_processor_list_of_the_game() {
    let (start, weather) = (pool_naming_processor_lists(), processors(""));
    let found = link_with(
        &[(POOL, start.as_str()), (PROCESSORS, weather.as_str())],
        &[],
        hosted(&[("processor list", "minecraft:mossify")]),
        LinkOptions::default(),
    );
    assert_eq!(
        said(&found, &["processor list"]),
        [missing_asset_error(
            POOL,
            &processors_of_element(2),
            "processor list",
            "demo:gone"
        )]
    );
}

/// A pool whose elements place the features `demo:vein` and `demo:gone`, and the feature
/// `demo:vein`.
fn pool_naming_features() -> [(&'static str, String); 2] {
    let vein = r#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:vein"}, "count": 16}}"#;
    let elements = [feature_element("demo:vein"), feature_element("demo:gone")].join(", ");
    [
        (POOL, pool("demo:start", "", &elements)),
        ("features/vein.json", vein.to_owned()),
    ]
}

#[cfg(feature = "feature")]
#[test]
fn a_feature_of_a_pool_element_nothing_defines_is_an_information_with_the_development_text() {
    let files = pool_naming_features();
    let found = link(
        &files.each_ref().map(|(path, text)| (*path, text.as_str())),
        &[],
    );
    assert_eq!(
        said(&found, &["feature"]),
        [feature_missing_info(
            POOL,
            "minecraft:template_pool/elements/1/element/feature",
            "feature",
            "demo:gone"
        )]
    );
    assert_eq!(
        texts(&found, "feature"),
        [
            "Cannot find 'feature' 'demo:gone' for 'feature_pool_element'. Make sure to include the 'namespace_name:' prefix."
        ]
    );
}

#[cfg(feature = "feature")]
#[test]
fn a_host_answers_for_a_feature_of_a_pool_element() {
    let files = pool_naming_features();
    let found = link_with(
        &files.each_ref().map(|(path, text)| (*path, text.as_str())),
        &[],
        hosted(&[("feature", "demo:gone")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["feature"]), []);
}

/// A jigsaw structure of the pack, and a structure feature of the game by the crate's list.
#[test]
fn a_structure_of_a_set_a_pack_defines_or_the_game_has_resolves() {
    let start = pool("demo:start", "", "");
    let ruin = structure("demo:ruin", "demo:start", "");
    for known in ["demo:ruin", "minecraft:village"] {
        let ruins = set(known);
        let found = link(
            &[
                (POOL, start.as_str()),
                (STRUCTURE, ruin.as_str()),
                (SET, ruins.as_str()),
            ],
            &[],
        );
        assert_eq!(said(&found, &["jigsaw structure"]), [], "{known}");
    }
}

#[test]
fn a_structure_of_a_set_nothing_defines_is_an_error() {
    let ruins = set("demo:gone");
    let found = link(&[(SET, ruins.as_str())], &[]);
    assert_eq!(
        said(&found, &["jigsaw structure"]),
        [missing_asset_error(
            SET,
            "minecraft:structure_set/structures/0/structure",
            "jigsaw structure",
            "demo:gone"
        )]
    );
}

#[test]
fn a_host_answers_for_a_structure_of_a_set() {
    let ruins = set("demo:gone");
    let found = link_with(
        &[(SET, ruins.as_str())],
        &[],
        hosted(&[("jigsaw structure", "demo:gone")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["jigsaw structure"]), []);
}

/// Without the `block_server` module nobody knows a pack's blocks.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_module_no_block_of_a_processor_is_told() {
    let weather =
        processors(r#"{"processor_type": "minecraft:block_ignore", "blocks": ["demo:lamp"]}"#);
    let found = link(&[(PROCESSORS, weather.as_str())], &[]);
    assert_eq!(said(&found, &["block"]), []);
}

/// The jigsaw block a structure starts at is in a template, read when the game
/// generates the structure.
#[test]
fn the_jigsaw_block_a_structure_starts_at_is_not_checked() {
    let pool = r#"{"format_version": "1.21.20", "minecraft:template_pool": {"description": {"identifier": "demo:start"}, "elements": []}}"#;
    let structure = r#"{"format_version": "1.21.20", "minecraft:jigsaw": {"description": {"identifier": "demo:ruin"}, "step": "surface_structures", "start_pool": "demo:start", "start_jigsaw_name": "demo:no_such_anchor", "max_depth": 4, "start_height": {"type": "constant", "value": {"absolute": 0}}}}"#;
    let set = stacks(
        &[
            ("worldgen/template_pools/start.json", pool),
            ("worldgen/structures/ruin.json", structure),
        ],
        &[],
        LoadOptions::default(),
    );
    let jigsaw = set.behavior.jigsaw();
    assert_eq!((jigsaw.structures.len(), jigsaw.pools.len()), (1, 1));
    tells_no_reference(jigsaw.diagnostics(), &set.link());
}

/// The tags of a processor are plain strings.
#[test]
fn the_block_tags_of_a_processor_are_not_checked() {
    let processors = r#"{"format_version": "1.21.20", "minecraft:processor_list": {"description": {"identifier": "demo:weather"}, "processors": [{"processor_type": "minecraft:protected_blocks", "value": "no_such_tag"}, {"processor_type": "minecraft:rule", "rules": [{"input_predicate": {"predicate_type": "minecraft:tag_match", "tag": "no_such_tag"}, "output_state": {"name": "minecraft:stone"}}]}]}}"#;
    let set = stacks(
        &[("worldgen/processors/weather.json", processors)],
        &[],
        LoadOptions::default(),
    );
    let jigsaw = set.behavior.jigsaw();
    assert_eq!(
        jigsaw.processors.len(),
        1,
        "{:#?}",
        jigsaw.processors.rejected()
    );
    tells_no_reference(jigsaw.diagnostics(), &set.link());
}
