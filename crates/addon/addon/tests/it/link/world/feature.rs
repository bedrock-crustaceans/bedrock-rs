//! The features a feature names. The feature a filter places, the tags a descriptor's Molang
//! names and what a condition asks are the game's to resolve when it places the feature:
//! nothing checks them.

#![allow(unused_imports, reason = "which tests compile depends on the features")]

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, StackSet};

use super::super::common::{hosted, stacks};
use super::common::{said, stacks_with_game, tells_no_reference, unresolved_info};

/// A feature document of the type `kind` (its payload key without `minecraft:`) at `version`,
/// named `id`, with `members` after its description.
pub(super) fn feature(version: &str, kind: &str, id: &str, members: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:{kind}": {{"description": {{"identifier": "{id}"}}{members}}}}}"#
    )
}

/// An ore feature `id`: a feature that names no other.
pub(super) fn vein(id: &str) -> String {
    feature("1.13.0", "ore_feature", id, r#", "count": 8"#)
}

/// Requires every feature file of the world to have loaded: a rejected file is linked by no
/// rule, and a test that expects no finding from it would prove nothing.
#[track_caller]
pub(super) fn all_loaded(set: &StackSet, files: usize) {
    let features = set.behavior.features();
    assert_eq!(features.len(), files, "{:#?}", features.rejected());
}

/// A document of [`naming`]: the file, the document, the JSON path of the member, and whether
/// only the game's own packs may use the type.
type NamingRow = (&'static str, String, &'static str, bool);

/// One document per member that names a feature, each naming the feature `target`: the file,
/// the document, the JSON path of the member, and whether the type is one only the game's own
/// packs may use.
fn naming(target: &str) -> Vec<NamingRow> {
    let mut documents = naming_of_lists_and_places(target);
    documents.extend(naming_of_layouts_and_trees(target));
    documents
}

/// A feature document of `kind`, called `demo:<kind>`.
fn f(version: &str, kind: &str, members: &str) -> String {
    feature(version, kind, &format!("demo:{kind}"), members)
}

/// The first documents of [`naming`]: the lists, and the members that place one feature.
fn naming_of_lists_and_places(target: &str) -> Vec<NamingRow> {
    vec![
        (
            "features/aggregate.json",
            f(
                "1.13.0",
                "aggregate_feature",
                &format!(r#", "features": ["demo:vein", "{target}"]"#),
            ),
            "minecraft:aggregate_feature/features/1",
            false,
        ),
        (
            "features/sequence.json",
            f(
                "1.13.0",
                "sequence_feature",
                &format!(r#", "features": ["{target}"]"#),
            ),
            "minecraft:sequence_feature/features/0",
            false,
        ),
        (
            "features/scatter.json",
            f(
                "1.21.10",
                "scatter_feature",
                &format!(
                    r#", "places_feature": "{target}", "distribution": {{"iterations": 1, "x": 0, "y": 0, "z": 0}}"#
                ),
            ),
            "minecraft:scatter_feature/places_feature",
            false,
        ),
        (
            "features/snap.json",
            f(
                "1.26.50",
                "snap_to_surface_feature",
                &format!(r#", "feature_to_snap": "{target}", "search_range": 4"#),
            ),
            "minecraft:snap_to_surface_feature/feature_to_snap",
            false,
        ),
        (
            "features/search.json",
            f(
                "1.13.0",
                "search_feature",
                &format!(
                    r#", "places_feature": "{target}", "search_volume": {{"min": [0, 0, 0], "max": [1, 1, 1]}}, "search_axis": "-y""#
                ),
            ),
            "minecraft:search_feature/places_feature",
            false,
        ),
        (
            "features/rect.json",
            f(
                "1.13.0",
                "rect_layout",
                &format!(
                    r#", "feature_areas": [{{"feature": "{target}", "area_dimensions": [1, 1]}}]"#
                ),
            ),
            "minecraft:rect_layout/feature_areas/0/feature",
            true,
        ),
        (
            "features/scan.json",
            f(
                "1.13.0",
                "scan_surface",
                &format!(r#", "scan_surface_feature": "{target}""#),
            ),
            "minecraft:scan_surface/scan_surface_feature",
            true,
        ),
        (
            "features/weighted.json",
            f(
                "1.13.0",
                "weighted_random_feature",
                &format!(r#", "features": [["demo:vein", 1], ["{target}", 2]]"#),
            ),
            "minecraft:weighted_random_feature/features/1/0",
            false,
        ),
    ]
}

/// The last documents of [`naming`]: the layouts, the patch and the trees.
fn naming_of_layouts_and_trees(target: &str) -> Vec<NamingRow> {
    vec![
        (
            "features/conditional.json",
            f(
                "1.13.0",
                "conditional_list",
                &format!(
                    r#", "conditional_features": [{{"places_feature": "{target}", "condition": "1"}}]"#
                ),
            ),
            "minecraft:conditional_list/conditional_features/0/places_feature",
            true,
        ),
        (
            "features/relative.json",
            f(
                "1.13.0",
                "surface_relative_threshold_feature",
                &format!(r#", "feature_to_place": "{target}""#),
            ),
            "minecraft:surface_relative_threshold_feature/feature_to_place",
            false,
        ),
        (
            "features/beards.json",
            f(
                "1.13.0",
                "beards_and_shavers",
                &format!(
                    r#", "places_feature": "{target}", "bounding_box_min": [0, 0, 0], "bounding_box_max": [1, 1, 1], "y_delta": 1.0, "surface_block_type": "minecraft:grass_block", "subsurface_block_type": "minecraft:dirt""#
                ),
            ),
            "minecraft:beards_and_shavers/places_feature",
            true,
        ),
        (
            "features/patch.json",
            f(
                "1.13.0",
                "vegetation_patch_feature",
                &format!(
                    r#", "replaceable_blocks": ["minecraft:stone"], "ground_block": "minecraft:moss_block", "vegetation_feature": "{target}", "depth": 1, "vertical_range": 5, "horizontal_radius": 2"#
                ),
            ),
            "minecraft:vegetation_patch_feature/vegetation_feature",
            false,
        ),
        (
            "features/fallen.json",
            feature(
                "1.13.0",
                "tree_feature",
                "demo:fallen",
                &format!(
                    r#", "fallen_trunk": {{"log_length": 3, "trunk_block": "minecraft:oak_log", "log_decoration_feature": "{target}"}}"#
                ),
            ),
            "minecraft:tree_feature/fallen_trunk/log_decoration_feature",
            false,
        ),
        (
            "features/poplar.json",
            feature(
                "1.26.20",
                "tree_feature",
                "demo:poplar",
                &format!(
                    r#", "poplar_trunk": {{"trunk_height": {{"range_min": 7, "range_max": 11}}, "trunk_block": "minecraft:oak_log", "remaining_trunk_height_above_branches": {{"range_min": 4, "range_max": 4}}, "amount_of_foliage_support_branches": {{"range_min": 1, "range_max": 4}}, "log_decoration_feature": "{target}"}}, "poplar_canopy": {{"radius": [{{"value": 5, "weight": 5}}], "height": {{"range_min": 5, "range_max": 6}}, "side_hole_chance": 0.15, "leaf_block": "minecraft:oak_leaves", "branch_block": "minecraft:oak_log"}}"#
                ),
            ),
            "minecraft:tree_feature/poplar_trunk/log_decoration_feature",
            false,
        ),
    ]
}

/// The world of [`naming`]: the documents of the game's own types in a pack the game ships,
/// the others in a pack of the world, and `more` in the world's pack too.
fn world_naming(target: &str, more: &[(&'static str, &str)], options: LoadOptions) -> StackSet {
    let documents = naming(target);
    let mut world: Vec<(&'static str, &str)> = more.to_vec();
    let mut game = Vec::new();
    for (path, text, _, internal) in &documents {
        if *internal {
            game.push((*path, text.as_str()));
        } else {
            world.push((*path, text.as_str()));
        }
    }
    let set = stacks_with_game(&world, &game, options);
    all_loaded(&set, documents.len() + more.len());
    set
}

#[test]
fn every_member_that_names_a_feature_nothing_defines_is_an_information() {
    let mut expected: Vec<_> = naming("demo:gone")
        .iter()
        .map(|(path, _, at, _)| unresolved_info(path, at, "feature", "demo:gone"))
        .collect();
    let mut found = said(&naming_a_feature_nothing_defines().link(), &["feature"]);
    expected.sort();
    found.sort();
    assert_eq!(found, expected);
}

/// Ours: feature references are lazy and the game logs nothing at load: an information, so a
/// lint.
#[test]
fn a_feature_nothing_defines_is_a_lint() {
    let set = naming_a_feature_nothing_defines();
    assert_eq!(
        said(
            &set.link_with(&LinkOptions {
                lints: false,
                ..Default::default()
            }),
            &["feature"]
        ),
        []
    );
}

/// The world of [`naming`], every member naming `demo:gone`, with the feature `demo:vein`.
fn naming_a_feature_nothing_defines() -> StackSet {
    let vein = vein("demo:vein");
    world_naming(
        "demo:gone",
        &[("features/vein.json", vein.as_str())],
        LoadOptions::default(),
    )
}

#[test]
fn a_feature_a_pack_defines_resolves_whatever_the_order_of_the_files() {
    // `features/zz_late.json` is read after every file that names it: a forward reference.
    let late = vein("demo:late");
    let set = world_naming(
        "demo:late",
        &[
            ("features/vein.json", &vein("demo:vein")),
            ("features/zz_late.json", late.as_str()),
        ],
        LoadOptions::default(),
    );
    assert_eq!(said(&set.link(), &["feature"]), []);
}

#[test]
fn a_host_answers_for_a_feature_of_the_game() {
    let set = world_naming(
        "minecraft:oak_tree_feature",
        &[],
        hosted(&[
            ("feature", "minecraft:oak_tree_feature"),
            ("feature", "demo:vein"),
            ("block", "minecraft:stone"),
            ("block", "minecraft:moss_block"),
            ("block", "minecraft:oak_log"),
            ("block", "minecraft:oak_leaves"),
            ("block", "minecraft:grass_block"),
            ("block", "minecraft:dirt"),
        ]),
    );
    assert_eq!(said(&set.link(), &["feature"]), []);
}

/// Without a host the crate has no list of the game's features: the name is missing.
#[test]
fn without_a_host_a_feature_of_the_game_is_missing() {
    let set = world_naming("minecraft:oak_tree_feature", &[], LoadOptions::default());
    // Each member, and `demo:vein` of the aggregate and of the weighted list.
    let mut expected: Vec<_> = naming("minecraft:oak_tree_feature")
        .iter()
        .map(|(path, _, at, _)| unresolved_info(path, at, "feature", "minecraft:oak_tree_feature"))
        .collect();
    expected.push(unresolved_info(
        "features/aggregate.json",
        "minecraft:aggregate_feature/features/0",
        "feature",
        "demo:vein",
    ));
    expected.push(unresolved_info(
        "features/weighted.json",
        "minecraft:weighted_random_feature/features/0/0",
        "feature",
        "demo:vein",
    ));
    let mut found = said(&set.link(), &["feature"]);
    expected.sort();
    found.sort();
    assert_eq!(found, expected);
}

/// A feature of the app's own definitions (which are of the `minecraft` namespace) is a feature
/// like any other.
#[test]
fn a_feature_of_the_app_s_definitions_resolves() {
    use bedrock_addon::load::AppData;
    use bedrock_addon::storage::PackPath;
    let app = AppData::from_files([(
        PackPath::from_static("definitions/features/own.json"),
        vein("minecraft:own").into_bytes(),
    )]);
    let sequence = feature(
        "1.13.0",
        "sequence_feature",
        "demo:sequence",
        r#", "features": ["minecraft:own", "demo:gone"]"#,
    );
    let set = stacks(
        &[("features/sequence.json", sequence.as_str())],
        &[],
        LoadOptions {
            app_data: Some(app),
            ..LoadOptions::default()
        },
    );
    assert_eq!(
        said(&set.link(), &["feature"]),
        [unresolved_info(
            "features/sequence.json",
            "minecraft:sequence_feature/features/1",
            "feature",
            "demo:gone"
        )]
    );
}

/// The game looks the feature up when it places the filter.
#[test]
fn the_feature_a_height_difference_filter_places_is_not_checked() {
    let filter = feature(
        "1.26.30",
        "height_difference_filter_feature",
        "demo:filter",
        r#", "places_feature": "demo:gone", "search_radius": 2"#,
    );
    let set = stacks(
        &[("features/filter.json", &filter)],
        &[],
        LoadOptions::default(),
    );
    let features = set.behavior.features();
    assert_eq!(features.len(), 1, "{:#?}", features.rejected());
    tells_no_reference(features.diagnostics(), &set.link());
}

/// A tag a descriptor's Molang names, and what a condition asks, are arguments of a
/// query: the game resolves them when the expression runs.
#[test]
fn the_tags_of_a_descriptor_and_what_a_condition_asks_are_not_checked() {
    let ore = feature(
        "1.13.0",
        "ore_feature",
        "demo:ore",
        r#", "count": 8, "replace_rules": [{"places_block": "minecraft:stone", "may_replace": [{"tags": "query.any_tag('no_such_tag')"}]}]"#,
    );
    let carver = feature(
        "1.13.0",
        "cave_carver_feature",
        "demo:carver",
        r#", "width_modifier": "query.noise(1.0, 2.0)""#,
    );
    let set = stacks(
        &[
            ("features/ore.json", &ore),
            ("features/carver.json", &carver),
        ],
        &[],
        LoadOptions::default(),
    );
    let features = set.behavior.features();
    assert_eq!(features.len(), 2, "{:#?}", features.rejected());
    tells_no_reference(features.diagnostics(), &set.link());
}

/// Without the `block_server` module nobody knows a pack's blocks.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_module_no_block_of_a_feature_is_told() {
    let ore = feature(
        "1.13.0",
        "ore_feature",
        "demo:ore",
        r#", "count": 8, "replace_rules": [{"places_block": "demo:lamp"}]"#,
    );
    let set = stacks(&[("features/ore.json", &ore)], &[], LoadOptions::default());
    all_loaded(&set, 1);
    assert_eq!(said(&set.link(), &["block"]), []);
}

/// Without the `structure` module nobody knows a pack's structures.
#[cfg(not(feature = "structure"))]
#[test]
fn without_the_structure_module_no_structure_of_a_feature_is_told() {
    let text = feature(
        "1.13.0",
        "structure_template_feature",
        "demo:template",
        r#", "structure_name": "demo:gone", "constraints": {}"#,
    );
    let set = stacks(
        &[("features/template.json", &text)],
        &[],
        LoadOptions::default(),
    );
    all_loaded(&set, 1);
    assert_eq!(said(&set.link(), &["structure"]), []);
}
