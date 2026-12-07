//! The schemas of the feature types other than scatter and single block: what each reads and
//! the members it refuses.

use bedrock_addon_core::shared::IntRange;
use bedrock_addon_family_feature::{BlockList, Chance, Feature, StepDirection, Surface};

use crate::common::{
    above_info, base_game, cx, doc, engine, error_at, fixture, has_text, loads, rejects,
};

#[test]
fn an_ore_s_replace_rules_are_read_at_1_13_0_and_1_26_0() {
    let members = r#""count": 8, "replace_rules": [{"places_block": "minecraft:diamond_ore", "may_replace": ["minecraft:stone"]}]"#;
    for version in ["1.13.0", "1.26.0"] {
        let Feature::Ore(ore) = loads(&doc(version, "ore_feature", members), &cx()).into_value()
        else {
            panic!("not an ore feature");
        };
        assert_eq!(ore.count.0, 8);
        assert_eq!(ore.replace_rules.as_ref().unwrap().len(), 1);
    }
}

#[test]
fn places_block_and_may_replace_at_an_ore_s_root_are_unknown_members() {
    let d = rejects(
        &doc(
            "1.13.0",
            "ore_feature",
            r#""count": 8, "places_block": "minecraft:diamond_ore", "may_replace": ["minecraft:stone"]"#,
        ),
        &cx(),
    );
    error_at(
        &d,
        "core/child_not_valid",
        "minecraft:ore_feature/places_block",
    );
    error_at(
        &d,
        "core/child_not_valid",
        "minecraft:ore_feature/may_replace",
    );
}

#[test]
fn an_ore_count_of_0_is_out_of_range() {
    let d = rejects(&doc("1.13.0", "ore_feature", r#""count": 0"#), &cx());
    error_at(&d, "core/outside_range", "count");
    assert!(has_text(
        &d,
        "Value '0' outside valid range [1, 2147483647]"
    ));
}

#[test]
fn empty_replace_rules_are_too_small() {
    let d = rejects(
        &doc(
            "1.13.0",
            "ore_feature",
            r#""count": 1, "replace_rules": []"#,
        ),
        &cx(),
    );
    error_at(&d, "core/array_too_small", "replace_rules");
    assert!(has_text(&d, "Array too small (0 < 1)"));
}

#[test]
fn the_tree_variants_of_the_fixture_are_read() {
    let Feature::Tree(tree) = loads(&fixture("tree_variants.json"), &cx()).into_value() else {
        panic!("not a tree feature");
    };
    let trunk = tree.acacia_trunk.as_ref().unwrap();
    let canopy = trunk
        .branches
        .as_ref()
        .unwrap()
        .branch_canopy
        .as_ref()
        .unwrap();
    assert_eq!(canopy.fancy_canopy.as_ref().unwrap().height.0, 2);
    assert!(tree.mangrove_roots.is_some());
    let decoration = tree
        .canopy
        .as_ref()
        .unwrap()
        .canopy_decoration
        .as_ref()
        .unwrap();
    assert_eq!(
        decoration
            .decoration_blocks_sequence
            .as_ref()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(decoration.step_direction, Some(StepDirection::Down));
    assert!(matches!(tree.base_block, Some(BlockList::Many(ref blocks)) if blocks.len() == 2));
}

#[test]
fn a_cherry_trunk_height_base_of_1_is_out_of_range() {
    let json = doc(
        "1.13.0",
        "tree_feature",
        r#""cherry_trunk": {
            "trunk_block": "minecraft:cherry_log",
            "trunk_height": {"base": 1},
            "branches": {
                "branch_horizontal_length": {"range_min": 2, "range_max": 4},
                "branch_start_offset_from_top": {"range_min": -4, "range_max": -3},
                "branch_end_offset_from_top": {"range_min": -1, "range_max": 0}
            }
        }"#,
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/outside_range", "cherry_trunk/trunk_height/base");
}

/// "{…} (all req)" in the game's schema marks the members of a container, "{…} (req)" the
/// container itself.
#[test]
fn an_all_req_container_may_be_left_out() {
    let fancy = doc(
        "1.13.0",
        "tree_feature",
        r#""fancy_trunk": {"trunk_width": 1, "trunk_block": "minecraft:oak_log", "width_scale": 1, "foliage_altitude_factor": 0.3}"#,
    );
    loads(&fancy, &cx());
    let mangrove = doc(
        "1.13.0",
        "tree_feature",
        r#""mangrove_trunk": {"trunk_width": 1, "trunk_block": "minecraft:mangrove_log"}"#,
    );
    loads(&mangrove, &cx());
}

#[test]
fn a_present_all_req_container_needs_every_member() {
    let half = doc(
        "1.13.0",
        "tree_feature",
        r#""fancy_trunk": {"trunk_width": 1, "trunk_block": "minecraft:oak_log", "width_scale": 1, "foliage_altitude_factor": 0.3, "branches": {"slope": 1}}"#,
    );
    error_at(
        &rejects(&half, &cx()),
        "core/required_child",
        "branches/density",
    );
}

#[test]
fn a_req_container_is_required() {
    let cherry = doc(
        "1.13.0",
        "tree_feature",
        r#""cherry_trunk": {"trunk_block": "minecraft:cherry_log", "trunk_height": {"base": 4}}"#,
    );
    error_at(
        &rejects(&cherry, &cx()),
        "core/required_child",
        "cherry_trunk/branches",
    );
}

/// A tree whose trunk decoration has `decoration_chance` 0.25.
fn decorated_tree() -> String {
    doc(
        "1.13.0",
        "tree_feature",
        r#""trunk": {"trunk_height": 4, "trunk_block": "minecraft:oak_log",
            "trunk_decoration": {"decoration_chance": 0.25, "decoration_block": "minecraft:vine"}}"#,
    )
}

/// The game's own trees write `"decoration_chance": 0.25`.
#[test]
fn a_decoration_chance_takes_a_number() {
    let Feature::Tree(tree) = loads(&decorated_tree(), &cx()).into_value() else {
        panic!("not a tree");
    };
    let decoration = tree
        .trunk
        .as_ref()
        .unwrap()
        .trunk_decoration
        .as_ref()
        .unwrap();
    assert_eq!(decoration.decoration_chance, Chance::Probability(0.25));
}

/// No other JSON type is a chance, and the two numbers of a ratio are integers: the proxy
/// sees the token's type.
#[test]
fn a_decoration_chance_of_another_json_type_is_refused() {
    for chance in [
        r#""5""#,
        "true",
        r#"{"numerator": "1", "denominator": 2}"#,
        r#"{"numerator": 1.5, "denominator": 2}"#,
        r#"{"numerator": 1}"#,
    ] {
        let d = rejects(&decorated_tree().replace("0.25", chance), &cx());
        error_at(
            &d,
            "core/invalid_type",
            "trunk_decoration/decoration_chance",
        );
    }
}

#[test]
fn a_geode_min_outer_wall_distance_above_its_maximum_is_out_of_range() {
    let members = |wall: u32, crack: &str| {
        format!(
            r#""filler": "minecraft:air", "inner_layer": "minecraft:amethyst_block",
            "alternate_inner_layer": "minecraft:budding_amethyst", "middle_layer": "minecraft:calcite",
            "outer_layer": "minecraft:smooth_basalt",
            "min_outer_wall_distance": {wall}, "max_outer_wall_distance": 5,
            "min_distribution_points": 3, "max_distribution_points": 5,
            "min_point_offset": 1, "max_point_offset": 3, "max_radius": 16,
            "crack_point_offset": 2.0, "generate_crack_chance": 0.95, "base_crack_size": {crack},
            "noise_multiplier": 0.025, "use_potential_placements_chance": 0.35,
            "use_alternate_layer0_chance": 0.083, "placements_require_layer0_alternate": true,
            "invalid_blocks_threshold": 1"#
        )
    };
    let d = rejects(&doc("1.13.0", "geode_feature", &members(11, "2.0")), &cx());
    error_at(&d, "core/outside_range", "min_outer_wall_distance");
    loads(&doc("1.13.0", "geode_feature", &members(4, "5.0")), &cx());
}

const TEMPLATE: &str = r#""structure_name": "demo:ruin""#;

#[test]
fn block_whitelist_is_an_alias_of_block_allowlist() {
    let json = doc(
        "1.13.0",
        "structure_template_feature",
        &format!(
            r#"{TEMPLATE}, "constraints": {{"block_intersection": {{"block_whitelist": ["minecraft:air"]}}}}"#
        ),
    );
    let Feature::StructureTemplate(feature) = loads(&json, &cx()).into_value() else {
        panic!("not a structure template feature");
    };
    let intersection = feature.constraints.block_intersection.as_ref().unwrap();
    assert_eq!(intersection.blocks().len(), 1);
    assert!(intersection.block_allowlist.is_none());
}

#[test]
fn a_block_intersection_needs_one_of_its_two_names() {
    let json = doc(
        "1.13.0",
        "structure_template_feature",
        &format!(r#"{TEMPLATE}, "constraints": {{"block_intersection": {{}}}}"#),
    );
    let d = rejects(&json, &cx());
    error_at(
        &d,
        "core/required_child",
        "block_intersection/block_allowlist",
    );
}

#[test]
fn a_facing_direction_of_up_is_refused() {
    let json = doc(
        "1.13.0",
        "structure_template_feature",
        &format!(r#"{TEMPLATE}, "facing_direction": "up", "constraints": {{}}"#),
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/invalid_value", "facing_direction");
}

/// A 1.26.30 structure template feature with `members` after its name and constraints.
fn template(members: &str) -> String {
    doc(
        "1.26.30",
        "structure_template_feature",
        &format!(r#""structure_name": "demo:ruin", "constraints": {{}}, {members}"#),
    )
}

#[test]
fn a_negative_ground_level_is_out_of_range() {
    error_at(
        &rejects(&template(r#""ground_level": -1"#), &cx()),
        "core/outside_range",
        "ground_level",
    );
}

#[test]
fn an_adjustment_radius_above_16_is_out_of_range() {
    error_at(
        &rejects(&template(r#""adjustment_radius": 17"#), &cx()),
        "core/outside_range",
        "adjustment_radius",
    );
}

/// `early_out_scheme: null` reads as the member left out (the game's default for both is
/// `none`).
#[test]
fn a_null_early_out_scheme_reads_as_an_absent_one() {
    let list = |tail: &str| {
        let json = doc(
            "1.13.0",
            "conditional_list",
            &format!(
                r#""conditional_features": [{{"places_feature": "demo:a", "condition": "1"}}]{tail}"#
            ),
        );
        match loads(&json, &base_game()).into_value() {
            Feature::ConditionalList(feature) => feature,
            other => panic!("not a conditional list: {other:?}"),
        }
    };
    let null = list(r#", "early_out_scheme": null"#);
    assert_eq!(null, list(""));
    assert_eq!(null.early_out_scheme, None);
    // Absent and `null` both mean the constructor's `none`.
    assert_eq!(
        null.early_out_scheme.unwrap_or_default(),
        bedrock_addon_family_feature::EarlyOutScheme::None
    );
}

#[test]
fn a_negative_height_difference_is_out_of_range() {
    let negative = doc(
        "1.26.30",
        "height_difference_filter_feature",
        r#""places_feature": "demo:y", "search_radius": 2, "min_required_upward_height_diff": -1"#,
    );
    let d = rejects(&negative, &cx());
    error_at(&d, "core/outside_range", "min_required_upward_height_diff");
}

#[test]
fn a_height_difference_filter_needs_search_radius() {
    let no_radius = doc(
        "1.26.30",
        "height_difference_filter_feature",
        r#""places_feature": "demo:y", "min_required_upward_height_diff": 1"#,
    );
    let d = rejects(&no_radius, &cx());
    error_at(&d, "core/required_child", "search_radius");
}

#[test]
fn a_multi_block_feature_needs_places_block() {
    let d = rejects(&doc("1.26.40", "multi_block_feature", ""), &cx());
    error_at(&d, "core/required_child", "places_block");
}

#[test]
fn a_search_volume_corner_has_exactly_three_elements() {
    let json = doc(
        "1.13.0",
        "search_feature",
        r#""places_feature": "demo:y", "search_volume": {"min": [0, 0], "max": [1, 1, 1, 1]}, "search_axis": "+y""#,
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/array_too_small", "search_volume/min");
    error_at(&d, "core/array_too_large", "search_volume/max");
    assert!(has_text(&d, "Array too small (2 < 3)"));
    assert!(has_text(&d, "Array too large (4 > 3)"));
}

#[test]
fn a_horizontal_tree_decoration_needs_places_block() {
    let d = rejects(
        &doc(
            "1.26.40",
            "horizontal_tree_decoration_feature",
            r#""bark_side_only": true"#,
        ),
        &cx(),
    );
    error_at(&d, "core/required_child", "places_block");
}

#[test]
fn a_poplar_trunk_height_below_its_minimum_is_refused() {
    let low = doc(
        "1.26.20",
        "tree_feature",
        r#""poplar_trunk": {"trunk_height": {"range_min": 0, "range_max": 4}, "trunk_block": "minecraft:poplar_log"}"#,
    );
    error_at(
        &rejects(&low, &cx()),
        "feature/range_min_out_of_range",
        "poplar_trunk/trunk_height",
    );
}

#[test]
fn a_poplar_trunk_needs_a_trunk_block() {
    let no_block = doc(
        "1.26.20",
        "tree_feature",
        r#""poplar_trunk": {"trunk_height": 8}"#,
    );
    error_at(
        &rejects(&no_block, &cx()),
        "core/required_child",
        "poplar_trunk/trunk_block",
    );
}

#[test]
fn the_vanilla_shelf_mushroom_is_read() {
    let json = fixture("shelf_mushroom_feature.json");
    let Feature::HorizontalTreeDecoration(feature) = loads(&json, &engine(1, 26, 40)).into_value()
    else {
        panic!("not a horizontal tree decoration");
    };
    assert_eq!(feature.bark_side_only, Some(true));
    assert_eq!(feature.allow_adjacent, Some(false));
}

#[test]
fn the_vanilla_orange_poplar_tree_is_read() {
    let json = fixture("orange_poplar_tree_feature.json");
    let Feature::Tree(tree) = loads(&json, &engine(1, 26, 40)).into_value() else {
        panic!("not a tree");
    };
    let canopy = tree.poplar_canopy.as_ref().unwrap();
    assert_eq!(canopy.radius.len(), 4);
    assert_eq!(canopy.side_hole_chance, Some(0.15));
    let trunk = tree.poplar_trunk.as_ref().unwrap();
    assert!(trunk.remaining_trunk_height_above_branches.is_some());
    assert_eq!(
        trunk
            .log_decoration_feature
            .as_ref()
            .map(bedrock_addon_core::id::Id::as_str),
        Some("minecraft:optional_shelf_mushroom_feature")
    );
}

#[test]
fn a_poplar_canopy_out_of_its_bounds_is_refused() {
    let base = fixture("orange_poplar_tree_feature.json");
    for (from, to, tail, id) in [
        (
            r#""height":{"range_min":5,"range_max":6}"#,
            r#""height":{"range_min":3,"range_max":5}"#,
            "poplar_canopy/height",
            "feature/range_min_out_of_range",
        ),
        (
            r#""side_hole_chance":0.15"#,
            r#""side_hole_chance":1.5"#,
            "poplar_canopy/side_hole_chance",
            "core/outside_range",
        ),
        (
            r#""radius":[{"value":5,"weight":5},{"value":6,"weight":5},{"value":7,"weight":1},{"value":8,"weight":1}]"#,
            r#""radius":[]"#,
            "poplar_canopy/radius",
            "core/array_too_small",
        ),
    ] {
        let compact = base.replace(['\n', ' '], "");
        assert!(compact.contains(from), "{from}");
        let d = rejects(&compact.replace(from, to), &engine(1, 26, 40));
        error_at(&d, id, tail);
    }
}

/// The game logs a level-3 line, then the `FloatRange` node's `_validate` returns false and
/// the schema fails.
#[test]
fn an_unparsed_carver_float_range_refuses_the_feature() {
    let d = rejects(
        &doc(
            "1.13.0",
            "cave_carver_feature",
            r#""y_scale": [0.1, 0.5, 0.9]"#,
        ),
        &cx(),
    );
    error_at(&d, "feature/float_range_array", "y_scale");
    assert!(has_text(
        &d,
        "Float range array was not parsed. Float range arrays should have 2 values."
    ));
}

#[test]
fn a_1_26_50_snap_feature_reads_search_range_and_a_wall_surface() {
    let new = doc(
        "1.26.50",
        "snap_to_surface_feature",
        r#""feature_to_snap": "demo:y", "search_range": 12, "allow_non_air_placement": true, "surface": "wall""#,
    );
    let Feature::SnapToSurface(feature) = loads(&new, &cx()).into_value() else {
        panic!("not a snap feature");
    };
    assert_eq!(feature.search_range.0, 12);
    assert_eq!(feature.surface, Some(Surface::Wall));
}

#[test]
fn the_vanilla_ice_crevasse_is_read() {
    let json = fixture("ice_crevasse_feature.json");
    let document = loads(&json, &cx());
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let Feature::Crevasse(crevasse) = document.into_value() else {
        panic!("not a crevasse");
    };
    // The members the file writes, which are held and not left to the accessors' defaults.
    assert_eq!(crevasse.max_length.as_ref().map(|v| v.0), Some(16));
    assert_eq!(crevasse.max_width.as_ref().map(|v| v.0), Some(4));
    assert_eq!(crevasse.min_footprint.as_ref().map(|v| v.0), Some(10));
    assert_eq!(crevasse.twistiness, Some(4.0));
    let depth = |range: &Option<IntRange>| range.as_ref().map(|range| (range.min, range.max));
    assert_eq!(depth(&crevasse.carve_depth), Some((6, 10)));
    assert_eq!(depth(&crevasse.fill_depth), Some((4, 6)));
    assert!(crevasse.fill_block.is_some() && crevasse.surface_block.is_some());
}

/// The accessors give the member, and the game's default for an absent one.
#[test]
fn a_crevasse_member_stands_over_the_game_s_default() {
    let read = |members: &str| {
        let Feature::Crevasse(crevasse) =
            loads(&doc("1.26.50", "crevasse_feature", members), &cx()).into_value()
        else {
            panic!("not a crevasse");
        };
        crevasse
    };
    let absent = read("");
    assert_eq!(
        (
            absent.longest(),
            absent.widest(),
            absent.footprint(),
            absent.curvature()
        ),
        (16, 4, 10, 4.0)
    );
    assert!(absent.carve_depth.is_none() && absent.fill_depth.is_none());
    assert!(absent.surface_block.is_none() && absent.fill_block.is_none());
    let written =
        read(r#""max_length": 7, "max_width": 3, "min_footprint": 20, "twistiness": 0.5"#);
    assert_eq!(
        (
            written.longest(),
            written.widest(),
            written.footprint(),
            written.curvature()
        ),
        (7, 3, 20, 0.5)
    );
}

#[test]
fn a_crevasse_member_at_either_end_of_its_bounds_is_read() {
    for members in [
        r#""max_length": 4, "max_width": 2, "min_footprint": 1, "twistiness": 0"#,
        r#""max_length": 16, "max_width": 8, "min_footprint": 32, "twistiness": 16"#,
        r#""carve_depth": {"range_min": 4, "range_max": 32}"#,
        r#""fill_depth": {"range_min": 0, "range_max": 32}"#,
    ] {
        let document = loads(&doc("1.26.50", "crevasse_feature", members), &cx());
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "{members}: {:#?}",
            document.diagnostics()
        );
    }
}

#[test]
fn a_crevasse_member_out_of_its_bounds_is_refused() {
    for (members, id, tail) in [
        (r#""max_width": 9"#, "core/outside_range", "max_width"),
        (r#""max_length": 3"#, "core/outside_range", "max_length"),
        (
            r#""min_footprint": 33"#,
            "core/outside_range",
            "min_footprint",
        ),
        (r#""twistiness": 16.5"#, "core/outside_range", "twistiness"),
        (
            r#""carve_depth": {"range_min": 2, "range_max": 10}"#,
            "feature/range_min_out_of_range",
            "carve_depth",
        ),
        (
            r#""fill_depth": {"range_min": 0, "range_max": 33}"#,
            "feature/range_max_out_of_range",
            "fill_depth",
        ),
    ] {
        let d = rejects(&doc("1.26.50", "crevasse_feature", members), &cx());
        error_at(&d, id, tail);
    }
}
