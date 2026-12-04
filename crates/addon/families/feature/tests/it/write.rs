//! Writing a feature back: parse, write, parse again and get the same feature, with no member
//! the author did not write; the history path written as read; the vanilla captures written
//! as captured.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_feature::{Feature, history};

use crate::common::{
    BEYOND_F32, DROP_4_CONDITIONAL_LISTS, ENGINE_DOCUMENT_STARTS, ERAS, above_info, base_game,
    cocoa_aged, compact, completed_engine_start, coordinate_at, cx, doc, drop_4, engine,
    engine_features, engine_internal_features, fixture, loads, round_trip, scatter_doc,
};

/// The documents of the public feature types, each at a version that accepts it.
fn public_type_documents() -> Vec<String> {
    vec![
        doc(
            "1.13.0",
            "aggregate_feature",
            r#""features": ["demo:a", "demo:b"], "early_out": "first_success""#,
        ),
        doc("1.13.0", "sequence_feature", r#""features": ["demo:a"]"#),
        doc(
            "1.13.0",
            "weighted_random_feature",
            r#""features": [["demo:a", 2], ["demo:b", 0.5]]"#,
        ),
        doc(
            "1.13.0",
            "search_feature",
            r#""places_feature": "demo:a", "search_volume": {"min": [-1, 0, -1], "max": [1, 4, 1]}, "search_axis": "-y", "required_successes": 2"#,
        ),
        doc(
            "1.13.0",
            "surface_relative_threshold_feature",
            r#""feature_to_place": "demo:a", "minimum_distance_below_surface": 3"#,
        ),
        doc(
            "1.13.0",
            "ore_feature",
            r#""count": 4, "discard_chance_on_air_exposure": 0.5, "replace_rules": [{"places_block": {"name": "minecraft:stone", "states": {"stone_type": "granite"}}, "may_replace": [{"tags": "q.any_tag('stone')"}]}]"#,
        ),
        doc(
            "1.21.40",
            "single_block_feature",
            r#""places_block": [{"block": "minecraft:stone", "weight": 2.5}], "enforce_placement_rules": true, "enforce_survivability_rules": false, "randomize_rotation": true, "may_attach_to": {"min_sides_must_attach": 2, "top": ["minecraft:stone"], "diagonal": "minecraft:dirt"}"#,
        ),
        doc(
            "1.13.0",
            "multiface_feature",
            r#""places_block": "minecraft:glow_lichen", "search_range": 20, "can_place_on_floor": true, "can_place_on_ceiling": true, "can_place_on_wall": true, "chance_of_spreading": 0.5, "can_place_on": ["minecraft:stone"]"#,
        ),
        doc(
            "1.13.0",
            "fossil_feature",
            r#""ore_block": "minecraft:coal_ore", "max_empty_corners": 4"#,
        ),
        doc(
            "1.13.0",
            "growing_plant_feature",
            r#""height_distribution": [[{"range_min": 1, "range_max": 12}, 2], [1, 1]], "growth_direction": "DOWN", "age": {"range_min": 17, "range_max": 26}, "body_blocks": [["minecraft:cave_vines", 4], [{"name": "minecraft:cave_vines_body_with_berries"}, 1]], "head_blocks": [["minecraft:cave_vines", 4]], "allow_water": true"#,
        ),
        doc(
            "1.13.0",
            "partially_exposed_blob_feature",
            r#""placement_radius_around_floor": 1, "placement_probability_per_valid_position": 0.5, "exposed_face": "down", "places_block": "minecraft:magma""#,
        ),
        doc(
            "1.13.0",
            "vegetation_patch_feature",
            r#""replaceable_blocks": ["minecraft:stone"], "ground_block": "minecraft:moss_block", "vegetation_feature": "demo:a", "surface": "ceiling", "depth": 1, "vertical_range": 5, "horizontal_radius": {"range_min": 4, "range_max": 7}, "extra_edge_column_chance": 0.3, "waterlogged": false"#,
        ),
        doc(
            "1.13.0",
            "cave_carver_feature",
            r#""fill_with": "minecraft:air", "width_modifier": 0.5, "skip_carve_chance": 15, "height_limit": 3, "y_scale": [0.1, 0.9], "floor_level": [-1, -0.4]"#,
        ),
        doc(
            "1.13.0",
            "underwater_cave_carver_feature",
            r#""fill_with": "minecraft:water", "replace_air_with": "minecraft:flowing_water", "width_modifier": "q.noise(1, 2)""#,
        ),
        doc(
            "1.26.30",
            "structure_template_feature",
            r#""structure_name": "demo:ruin", "adjustment_radius": 4, "facing_direction": "west", "rotate_around_center": true, "ground_level": 2, "constraints": {"grounded": {}, "unburied": {}, "block_intersection": {"block_allowlist": ["minecraft:air"], "only_check_intersection_for_motion_blocking_blocks": false}, "leveled": {"max_steepness": 3}}"#,
        ),
        doc(
            "1.26.50",
            "snap_to_surface_feature",
            r#""feature_to_snap": "demo:a", "search_range": 8, "surface": "random_horizontal", "allow_air_placement": false, "allowed_surface_blocks": ["minecraft:stone"], "embed_in_surface": true"#,
        ),
        doc(
            "1.26.30",
            "height_difference_filter_feature",
            r#""places_feature": "demo:a", "search_radius": 2, "max_allowed_downward_height_diff": 4"#,
        ),
        doc(
            "1.26.40",
            "multi_block_feature",
            r#""places_block": "demo:lamp", "enforce_placement_rules": true, "may_replace": ["minecraft:air"]"#,
        ),
        doc(
            "1.26.50",
            "multipart_block_column_feature",
            r#""tip_block": "minecraft:pointed_dripstone", "frustum_block": "minecraft:pointed_dripstone", "middle_block": "minecraft:pointed_dripstone", "base_block": "minecraft:pointed_dripstone", "height_range": [2, 6], "weighted_heights": [{"value": 3, "weight": 2}], "direction": "DOWN""#,
        ),
        doc(
            "1.13.0",
            "conditional_list",
            r#""conditional_features": [{"places_feature": "demo:a", "condition": "q.noise(1, 2) > 0"}], "early_out_scheme": "placement_success""#,
        ),
    ]
}

/// The documents of the engine-internal feature types, written by the base game only.
fn internal_type_documents() -> Vec<String> {
    vec![
        doc(
            "1.13.0",
            "rect_layout",
            r#""ratio_of_empty_space": 0.5, "feature_areas": [{"feature": "demo:a", "area_dimensions": [4, 4]}]"#,
        ),
        doc(
            "1.13.0",
            "scan_surface",
            r#""scan_surface_feature": "demo:a""#,
        ),
        doc(
            "1.13.0",
            "beards_and_shavers",
            r#""places_feature": "demo:a", "bounding_box_min": [0, 0, 0], "bounding_box_max": [8, 4, 8], "y_delta": 0.5, "surface_block_type": "minecraft:grass_block", "subsurface_block_type": "minecraft:dirt", "beard_raggedness_min": 0.1, "beard_raggedness_max": 0.6"#,
        ),
        doc(
            "1.13.0",
            "sculk_patch_feature",
            r#""can_place_sculk_patch_on": ["minecraft:stone"], "central_block": "minecraft:sculk_catalyst", "central_block_placement_chance": 0.5, "cursor_count": 10, "charge_amount": 32, "spread_attempts": 64, "growth_rounds": 0, "spread_rounds": 1, "extra_growth_chance": {"range_min": 1, "range_max": 3}"#,
        ),
    ]
}

#[test]
fn every_public_type_round_trips() {
    for json in &public_type_documents() {
        round_trip(json, &cx());
    }
}

#[test]
fn the_vanilla_fixtures_round_trip() {
    for json in [
        fixture("scatter_1_13_0.json"),
        fixture("tree_variants.json"),
        fixture("orange_poplar_tree_feature.json"),
        fixture("shelf_mushroom_feature.json"),
    ] {
        round_trip(&json, &engine(1, 26, 50));
    }
}

#[test]
fn every_internal_type_round_trips_from_a_base_game_pack() {
    for json in &internal_type_documents() {
        round_trip(json, &base_game());
    }
}

#[test]
fn absent_members_are_not_written() {
    let written = round_trip(
        &doc(
            "1.21.40",
            "single_block_feature",
            r#""enforce_placement_rules": true, "enforce_survivability_rules": true, "may_attach_to": {}"#,
        ),
        &cx(),
    );
    for absent in [
        "randomize_rotation",
        "min_sides_must_attach",
        "auto_rotate",
        "diagonal",
        "places_block",
    ] {
        assert!(!written.contains(absent), "{absent} written: {written}");
    }
    assert!(written.contains(r#""may_attach_to": {}"#), "{written}");
}

#[test]
fn an_older_document_is_written_at_its_type_s_newest_format() {
    let written = loads(&fixture("scatter_1_13_0.json"), &cx())
        .to_json()
        .unwrap();
    assert!(
        written.contains(r#""format_version": "1.21.10""#),
        "{written}"
    );
    assert!(written.contains(r#""distribution""#));
}

#[test]
fn the_history_path_writes_a_document_as_read() {
    let json = fixture("scatter_1_13_0.json");
    let path = PackPath::from_static("features/scatter.json");
    let as_written = Feature::parse_as_written(&path, json.as_bytes(), &cx()).unwrap();
    assert!(matches!(
        as_written.value(),
        history::FeatureHistory::Scatter(history::ScatterHistory::V1_13_0(_))
    ));
    let text = as_written.to_json().unwrap();
    assert!(text.contains(r#""format_version": "1.13.0""#));
    let again = Feature::parse_as_written(&path, text.as_bytes(), &cx()).unwrap();
    assert_eq!(as_written.value(), again.value());
}

#[test]
fn an_upgraded_form_the_newest_schema_refuses_is_written_at_its_own_version() {
    // A 1.13.0 `{tags}` places_block has no 1.21.40 form, and a 1.13.0 scatter without `x`
    // none at 1.21.10: both are written in the layout that accepts them.
    for json in [
        doc(
            "1.13.0",
            "single_block_feature",
            r#""places_block": {"tags": "q.any_tag('stone')"}, "enforce_placement_rules": true, "enforce_survivability_rules": true, "may_attach_to": {"top": "minecraft:stone"}"#,
        ),
        doc(
            "1.13.0",
            "scatter_feature",
            r#""places_feature": "demo:y", "iterations": 1, "y": 0, "z": 0"#,
        ),
    ] {
        let written = round_trip(&json, &cx());
        assert!(
            written.contains(r#""format_version": "1.13.0""#),
            "{written}"
        );
    }
}

/// The author's `2.0` stays a real token.
#[test]
fn an_integral_real_is_written_as_a_real() {
    let geode = doc(
        "1.13.0",
        "geode_feature",
        r#""filler": "minecraft:air", "inner_layer": "minecraft:amethyst_block",
        "alternate_inner_layer": "minecraft:budding_amethyst", "middle_layer": "minecraft:calcite",
        "outer_layer": "minecraft:smooth_basalt", "min_outer_wall_distance": 4,
        "max_outer_wall_distance": 7, "min_distribution_points": 3, "max_distribution_points": 5,
        "min_point_offset": 1, "max_point_offset": 3, "max_radius": 16,
        "crack_point_offset": 2.0, "generate_crack_chance": 0.95, "base_crack_size": 2.0,
        "noise_multiplier": 0.025, "use_potential_placements_chance": 0.35,
        "use_alternate_layer0_chance": 0.083, "placements_require_layer0_alternate": true,
        "invalid_blocks_threshold": 1"#,
    );
    let written = round_trip(&geode, &cx());
    assert!(
        written.contains(r#""crack_point_offset": 2.0"#),
        "{written}"
    );
    assert!(written.contains(r#""max_radius": 16,"#), "{written}");
}

/// `block_whitelist` keeps its key.
#[test]
fn an_alias_key_is_written_as_the_author_wrote_it() {
    let template = doc(
        "1.13.0",
        "structure_template_feature",
        r#""structure_name": "demo:ruin", "constraints": {"block_intersection": {"block_whitelist": ["minecraft:air"]}}"#,
    );
    let written = round_trip(&template, &cx());
    assert!(written.contains("block_whitelist"), "{written}");
    assert!(!written.contains("block_allowlist"), "{written}");
}

/// This deliberately differs from the game, whose step gives `may_attach_to` an empty
/// `diagonal: []`: the member is left absent, the same empty set, so the write-back invents
/// nothing.
#[test]
fn the_single_block_step_s_empty_diagonal_list_is_not_written() {
    let document = loads(
        &doc(
            "1.21.30",
            "single_block_feature",
            r#""enforce_placement_rules": true, "enforce_survivability_rules": true, "may_attach_to": {"top": "minecraft:stone"}"#,
        ),
        &cx(),
    );
    let Feature::SingleBlock(feature) = document.value() else {
        panic!("not a single block feature");
    };
    assert_eq!(feature.may_attach_to.as_ref().unwrap().diagonal, None);
    let written = document.value().to_json().unwrap();
    assert!(!written.contains("diagonal"), "{written}");
}

#[test]
fn a_clamped_state_value_is_written_as_the_largest_finite_double() {
    for (number, held) in [
        ("1e999", "1.7976931348623157e308"),
        ("-1e999", "-1.7976931348623157e308"),
    ] {
        let document = loads(&cocoa_aged(number), &cx());
        let written = document.to_json().expect("a feature that loads is written");
        assert!(written.contains(held), "{written}");
        let again = loads(&written, &cx());
        assert_eq!(again.to_json().ok(), Some(written), "{number}");
    }
}

/// A scatter number beyond a float is written clamped and reads back without the finding.
#[test]
fn a_clamped_scatter_number_is_written_clamped_and_reads_back_clean() {
    for (version, _) in ERAS {
        for (members, tail, _, expected) in BEYOND_F32 {
            let what = format!("{version} {members}");
            let document = loads(&scatter_doc(version, members), &cx());
            let written = document.to_json().unwrap();
            let again = loads(&written, &cx());
            assert_eq!(again.value(), document.value(), "{what}");
            assert_eq!(
                coordinate_at(again.value(), tail),
                bedrock_addon_core::molang::Molang::Const(expected),
                "{what}"
            );
            assert!(above_info(again.diagnostics()).is_empty(), "{what}");
        }
    }
}

#[test]
fn a_conditional_list_entry_without_a_condition_is_written_without_one() {
    let document = loads(&drop_4("hosted_coal_ore_feature.json"), &base_game());
    let written = document.to_json().expect("written");
    assert_eq!(written.matches("\"condition\"").count(), 2, "{written}");
}

/// Every drop-4 conditional list round-trips, and written in the captures' style it is the
/// capture byte for byte but for its `format_version`: the type's one struct is `v1_13_0`, and
/// the writer stamps the struct's version.
#[test]
fn the_drop_4_conditional_lists_are_written_as_the_capture() {
    for name in DROP_4_CONDITIONAL_LISTS {
        let capture = drop_4(name);
        round_trip(&capture, &cx());
        let expected = capture.replace(
            r#""format_version":"1.26.40""#,
            r#""format_version":"1.13.0""#,
        );
        assert_eq!(compact(&capture, &cx()), expected, "{name}");
    }
}

#[test]
fn the_1_26_50_drop_4_snap_feature_is_written_as_the_capture() {
    let snow = drop_4("snow_layer_snap_to_floor_feature.json");
    round_trip(&snow, &base_game());
    assert_eq!(compact(&snow, &base_game()), snow);
}

/// The 1.26.40 file is written at the newest format, `format_version` 1.26.50 and its
/// `vertical_search_range` as `search_range`, every other member as read: the same JSON value,
/// not byte for byte: the writer puts `allowed_surface_blocks` in the struct's order (after
/// `allow_underwater_placement`), where the capture has it before `vertical_search_range`.
#[test]
fn the_1_26_40_drop_4_snap_feature_is_written_at_1_26_50_with_the_same_value() {
    let ice = drop_4("ice_crystal_snap_to_floor_feature.json");
    round_trip(&ice, &base_game());
    let expected = ice
        .replace(
            r#""format_version":"1.26.40""#,
            r#""format_version":"1.26.50""#,
        )
        .replace(r#""vertical_search_range""#, r#""search_range""#);
    let written = compact(&ice, &base_game());
    assert_ne!(written, expected, "now byte for byte: tighten this test");
    let written: bedrock_addon_json::Value =
        bedrock_addon_json::from_str_jsonc(&written).expect("JSON");
    let expected: bedrock_addon_json::Value =
        bedrock_addon_json::from_str_jsonc(&expected).expect("JSON");
    assert_eq!(written, expected);
}

#[test]
fn the_engine_s_features_round_trip() {
    for (_, text) in engine_features() {
        round_trip(&text, &cx());
    }
}

#[test]
fn the_engine_s_internal_features_round_trip_from_a_base_game_pack() {
    for (_, _, text) in engine_internal_features() {
        round_trip(&text, &base_game());
    }
}

#[test]
fn the_engine_s_completed_document_starts_round_trip() {
    for name in ENGINE_DOCUMENT_STARTS {
        round_trip(&completed_engine_start(name), &cx());
    }
}
