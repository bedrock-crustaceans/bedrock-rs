//! `format_version` handling: what parses as which version, each type's floor, the engine
//! gates of types and members, and `min_engine_version`.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity, codes as core_codes};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::{FormatVersion, MinEngineVersion};
use bedrock_addon_family_feature::{EarlyOutScheme, Feature, Surface, history};

use crate::common::{
    ENFORCE, NESTED_LAYOUT, ROOT_LAYOUT, cx, doc, engine, error_at, fixture, has_text, loads,
    rejects, with,
};

#[test]
fn a_document_below_1_13_0_has_no_parser_for_its_version() {
    for (key, members) in [
        ("ore_feature", r#""count": 4"#),
        ("aggregate_feature", r#""features": ["demo:y"]"#),
        (
            "scatter_feature",
            r#""places_feature": "demo:y", "iterations": 1, "x": 0, "y": 0, "z": 0"#,
        ),
    ] {
        let d = rejects(&doc("1.12.0", key, members), &cx());
        let finding = d
            .iter()
            .find(|f| f.severity == Severity::Error)
            .expect("an error");
        assert!(
            finding
                .code
                .args_of(&core_codes::NO_PARSER_FOR_VERSION)
                .is_some_and(|args| args[0] == "1.12.0"),
            "{d:#?}"
        );
        assert_eq!(finding.location.json_path.to_string(), "format_version");
    }
}

#[test]
fn a_document_without_a_format_version_is_refused() {
    let json =
        r#"{"minecraft:ore_feature": {"description": {"identifier": "demo:x"}, "count": 1}}"#;
    let d = rejects(json, &cx());
    let finding = d.iter().find(|f| f.severity == Severity::Error).unwrap();
    assert!(finding.code.is(&core_codes::NO_VALID_VERSION));
}

#[test]
fn a_type_newer_than_the_engine_is_an_unknown_payload_key() {
    let json = doc(
        "1.13.0",
        "height_difference_filter_feature",
        r#""places_feature": "demo:y", "search_radius": 2, "max_allowed_upward_height_diff": 3"#,
    );
    let d = rejects(&json, &engine(1, 26, 20));
    assert!(
        d.iter()
            .next()
            .unwrap()
            .is(&core_codes::UNKNOWN_PAYLOAD_KEY)
    );
    loads(&json, &engine(1, 26, 30));
}

/// A snap feature at 1.13.0 that embeds in its surface, a member of engine 1.26.20.
fn embedding_snap() -> String {
    doc(
        "1.13.0",
        "snap_to_surface_feature",
        r#""feature_to_snap": "demo:y", "vertical_search_range": 4, "embed_in_surface": true"#,
    )
}

#[test]
fn embed_in_surface_needs_engine_1_26_20() {
    error_at(
        &rejects(&embedding_snap(), &engine(1, 26, 10)),
        "core/child_not_valid",
        "embed_in_surface",
    );
    loads(&embedding_snap(), &engine(1, 26, 20));
}

#[test]
fn an_engine_gated_member_newer_than_the_pack_s_min_engine_version_is_an_information() {
    let mut old_pack = cx();
    old_pack.min_engine_version = Some(MinEngineVersion::new(1, 26, 10));
    let document = loads(&embedding_snap(), &old_pack);
    assert!(document.diagnostics().iter().any(|f| {
        f.severity == Severity::Info
            && f.code
                == core_codes::FIELD_SINCE_ENGINE.with([FormatVersion::new(1, 26, 20).to_string()])
            && f.location
                .json_path
                .to_string()
                .ends_with("embed_in_surface")
    }));
    assert!(loads(&embedding_snap(), &cx()).diagnostics().is_empty());
}

/// The check judges a member by the engine on the value the document upgrades to, so the read
/// of the newest struct, which knows the same member, leaves it alone.
#[test]
fn an_engine_gated_member_is_told_once_at_every_format() {
    for (format, search) in [
        ("1.13.0", "vertical_search_range"),
        ("1.26.50", "search_range"),
    ] {
        let json = doc(
            format,
            "snap_to_surface_feature",
            &format!(r#""feature_to_snap": "demo:y", "{search}": 4, "embed_in_surface": true"#),
        );
        let mut old_pack = cx();
        old_pack.min_engine_version = Some(MinEngineVersion::new(1, 26, 10));
        let document = loads(&json, &old_pack);
        let told = document
            .diagnostics()
            .iter()
            .filter(|f| f.code.id() == "core/field_since_engine")
            .count();
        assert_eq!(told, 1, "format {format}: {:?}", document.diagnostics());
    }
}

#[test]
fn ground_level_needs_engine_1_26_30() {
    let json = doc(
        "1.26.30",
        "structure_template_feature",
        r#""structure_name": "demo:ruin", "constraints": {}, "ground_level": 1"#,
    );
    error_at(
        &rejects(&json, &engine(1, 26, 20)),
        "core/child_not_valid",
        "ground_level",
    );
}

#[test]
fn max_steepness_is_bounded_from_engine_1_26_50() {
    let json = doc(
        "1.26.30",
        "structure_template_feature",
        r#""structure_name": "demo:ruin", "constraints": {"leveled": {"max_steepness": 9}}"#,
    );
    error_at(
        &rejects(&json, &cx()),
        "core/outside_range",
        "constraints/leveled/max_steepness",
    );
    loads(&json, &engine(1, 26, 40));
}

const CONDITIONAL: &str = r#""conditional_features": [{"places_feature": "demo:y", "condition": "1"}], "early_out_scheme": "none""#;

/// The explicit `none` engine gate at its edge: refused on an engine of 1.26.49, read on
/// 1.26.50.
#[test]
fn an_explicit_early_out_scheme_none_needs_engine_1_26_50() {
    let mut below = engine(1, 26, 49);
    below.is_base_game_pack = true;
    let d = rejects(&doc("1.13.0", "conditional_list", CONDITIONAL), &below);
    let found = with(&d, "core/invalid_value", Severity::Error);
    assert_eq!(found.len(), 1, "{d:#?}");
    assert!(
        found[0]
            .location
            .json_path
            .to_string()
            .ends_with("minecraft:conditional_list/early_out_scheme"),
        "{d:#?}"
    );
    let Feature::ConditionalList(list) = loads(
        &doc("1.13.0", "conditional_list", CONDITIONAL),
        &engine(1, 26, 50),
    )
    .into_value() else {
        panic!("not a conditional list");
    };
    assert_eq!(list.early_out_scheme, Some(EarlyOutScheme::None));
}

/// `horizontal_tree_decoration_feature` is registered with engine 1.26.40: an older engine
/// does not know the payload key.
#[test]
fn the_vanilla_shelf_mushroom_needs_engine_1_26_40() {
    let d = rejects(&fixture("shelf_mushroom_feature.json"), &engine(1, 26, 30));
    assert!(
        d.iter()
            .next()
            .unwrap()
            .is(&core_codes::UNKNOWN_PAYLOAD_KEY),
        "{d:#?}"
    );
}

#[test]
fn the_vanilla_orange_poplar_tree_needs_engine_1_26_40() {
    let d = rejects(
        &fixture("orange_poplar_tree_feature.json"),
        &engine(1, 26, 30),
    );
    error_at(&d, "core/child_not_valid", "poplar_trunk");
}

/// This deliberately differs from the game, whose builder has no gate: the poplar parts are
/// read from engine 1.26.40 only (`since_engine`).
#[test]
fn poplar_parts_need_engine_1_26_40() {
    let json = doc(
        "1.26.20",
        "tree_feature",
        r#""poplar_trunk": {"trunk_height": 8, "trunk_block": "minecraft:poplar_log"}"#,
    );
    error_at(
        &rejects(&json, &engine(1, 26, 30)),
        "core/child_not_valid",
        "poplar_trunk",
    );
    loads(&json, &engine(1, 26, 40));
}

/// `d` is the one unknown-type error, at the document root (the payload key the engine does
/// not know).
#[track_caller]
fn unknown_feature_type(d: &Diagnostics, key: &str) {
    assert_eq!(d.len(), 1, "{d:#?}");
    let finding = d.iter().next().unwrap();
    assert!(
        matches!(finding.code.id(), "core/unknown_payload_key"),
        "{d:#?}"
    );
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.location.json_path.segments().len(), 0, "{d:#?}");
    assert!(has_text(
        d,
        &format!("Could not find registered feature type that matches name 'minecraft:{key}'")
    ));
}

/// A type registered at `MultiBlockFeatureUpdate` (format 1.26.40) is in no schema below it: a
/// document there meets "Could not find registered feature type that matches name '%s'".
#[track_caller]
fn unknown_below_1_26_40(key: &str, members: &str) {
    let d = rejects(&doc("1.26.39", key, members), &cx());
    unknown_feature_type(&d, key);
}

#[test]
fn multi_block_feature_is_an_unknown_type_below_format_1_26_40() {
    let members = r#""places_block": "demo:lamp""#;
    unknown_below_1_26_40("multi_block_feature", members);
    loads(&doc("1.26.40", "multi_block_feature", members), &cx());
}

const CREVASSE: &str = r#""max_width": 4"#;

/// `crevasse_feature` is registered at feature version 6 (format 1.26.50) by engine 1.26.70:
/// a document below the format is in no schema of the type, and an older engine has not
/// registered the type at all.
#[test]
fn crevasse_feature_needs_format_1_26_50_and_engine_1_26_70() {
    loads(
        &doc("1.26.50", "crevasse_feature", CREVASSE),
        &engine(1, 26, 70),
    );
    let below_format = rejects(&doc("1.26.49", "crevasse_feature", CREVASSE), &cx());
    unknown_feature_type(&below_format, "crevasse_feature");
    let old_engine = rejects(
        &doc("1.26.50", "crevasse_feature", CREVASSE),
        &engine(1, 26, 60),
    );
    unknown_feature_type(&old_engine, "crevasse_feature");
}

const MULTIPART: &str = r#""tip_block": "minecraft:pointed_dripstone", "frustum_block": "minecraft:pointed_dripstone", "middle_block": "minecraft:pointed_dripstone", "base_block": "minecraft:pointed_dripstone", "height_range": [2, 6], "weighted_heights": [{"value": 3, "weight": 2}], "direction": "DOWN""#;

/// `multipart_block_column_feature` is registered at `MultiBlockFeatureUpdate` (the fifth
/// feature update): its format floor is 1.26.40, as `multi_block_feature`'s, and an engine of
/// 1.26.40 has it.
#[test]
fn multipart_block_column_feature_has_its_format_floor_at_1_26_40() {
    let at_floor = doc("1.26.40", "multipart_block_column_feature", MULTIPART);
    let Feature::MultipartBlockColumn(_) = loads(&at_floor, &engine(1, 26, 40)).into_value() else {
        panic!("not a multipart block column");
    };
    unknown_below_1_26_40("multipart_block_column_feature", MULTIPART);
    loads(
        &doc("1.26.40", "multipart_block_column_feature", MULTIPART),
        &cx(),
    );
}

/// The other side of the engine gate: an engine of 1.26.39 has not registered the type, so a
/// 1.26.40 document is the unknown-type error.
#[test]
fn multipart_block_column_feature_is_unknown_to_an_engine_below_1_26_40() {
    let at_floor = doc("1.26.40", "multipart_block_column_feature", MULTIPART);
    let d = rejects(&at_floor, &engine(1, 26, 39));
    unknown_feature_type(&d, "multipart_block_column_feature");
}

const SNAP: &str = r#""feature_to_snap": "demo:y""#;

/// The range-name gate at its edge (`getMinFormatVersion(6)`): 1.26.49 reads
/// `vertical_search_range` and refuses `search_range`; 1.26.50 the other way round.
#[test]
fn the_snap_range_name_changes_between_1_26_49_and_1_26_50() {
    let at = |version: &str, member: &str| {
        doc(
            version,
            "snap_to_surface_feature",
            &format!(r#"{SNAP}, "{member}": 12"#),
        )
    };
    loads(&at("1.26.49", "vertical_search_range"), &cx());
    loads(&at("1.26.50", "search_range"), &cx());
    for (version, member) in [
        ("1.26.49", "search_range"),
        ("1.26.50", "vertical_search_range"),
    ] {
        let d = rejects(&at(version, member), &cx());
        error_at(&d, "core/child_not_valid", member);
    }
}

/// `_buildSchema<SnapToSurfaceFeature>` gates only the search-range name on format 1.26.50;
/// `allow_non_air_placement` and the `wall` surface (setter, no version check) are in every
/// schema.
#[test]
fn allow_non_air_placement_and_wall_are_read_below_1_26_50() {
    let old = doc(
        "1.26.20",
        "snap_to_surface_feature",
        &format!(
            r#"{SNAP}, "vertical_search_range": 12, "surface": "wall", "allow_non_air_placement": true"#
        ),
    );
    let document = loads(&old, &cx());
    assert!(
        crate::common::above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let Feature::SnapToSurface(feature) = document.into_value() else {
        panic!("not a snap feature");
    };
    assert_eq!(feature.surface, Some(Surface::Wall));
    assert_eq!(feature.allow_non_air_placement, Some(true));
    assert_eq!(feature.search_range.0, 12);
}

#[test]
fn the_1_21_40_single_block_members_are_unknown_in_a_1_21_30_document() {
    for (member, tail) in [
        (r#""randomize_rotation": true"#, "randomize_rotation"),
        (r#""may_not_attach_to": {}"#, "may_not_attach_to"),
        (
            r#""may_attach_to": {"diagonal": "minecraft:stone"}"#,
            "may_attach_to/diagonal",
        ),
    ] {
        let json = doc(
            "1.21.30",
            "single_block_feature",
            &format!("{ENFORCE}, {member}"),
        );
        let d = rejects(&json, &cx());
        error_at(&d, "core/child_not_valid", tail);
    }
}

#[test]
fn a_weighted_places_block_is_the_wrong_type_in_a_1_21_30_document() {
    let json = doc(
        "1.21.30",
        "single_block_feature",
        &format!(r#"{ENFORCE}, "places_block": [{{"block": "minecraft:stone", "weight": 1}}]"#),
    );
    let d = rejects(&json, &cx());
    error_at(&d, "core/invalid_type", "places_block");
}

#[test]
fn a_1_21_10_scatter_feature_without_distribution_is_refused() {
    let json = doc(
        "1.21.10",
        "scatter_feature",
        r#""places_feature": "demo:y""#,
    );
    let d = rejects(&json, &cx());
    error_at(
        &d,
        "core/required_child",
        "minecraft:scatter_feature/distribution",
    );
}

#[test]
fn a_1_13_0_scatter_feature_with_distribution_is_refused() {
    let json = doc(
        "1.13.0",
        "scatter_feature",
        r#""places_feature": "demo:y", "iterations": 1, "distribution": {"iterations": 1, "x": 0, "y": 0, "z": 0}"#,
    );
    let d = rejects(&json, &cx());
    error_at(
        &d,
        "core/child_not_valid",
        "minecraft:scatter_feature/distribution",
    );
    assert!(has_text(&d, "child 'distribution' not valid here."));
}

#[test]
fn the_root_layout_is_read_up_to_1_21_0_and_distribution_from_1_21_10() {
    loads(&doc("1.21.0", "scatter_feature", ROOT_LAYOUT), &cx());
    error_at(
        &rejects(&doc("1.21.10", "scatter_feature", ROOT_LAYOUT), &cx()),
        "core/child_not_valid",
        "minecraft:scatter_feature/iterations",
    );
    loads(&doc("1.21.10", "scatter_feature", NESTED_LAYOUT), &cx());
    error_at(
        &rejects(&doc("1.21.0", "scatter_feature", NESTED_LAYOUT), &cx()),
        "core/child_not_valid",
        "minecraft:scatter_feature/distribution",
    );
}

#[test]
fn a_document_at_its_type_s_only_struct_reads_as_that_struct_in_history() {
    let json = doc("1.13.0", "ore_feature", r#""count": 2"#);
    let path = PackPath::from_static("features/ore.json");
    let as_written = Feature::parse_as_written(&path, json.as_bytes(), &cx()).unwrap();
    assert!(matches!(
        as_written.value(),
        history::FeatureHistory::Ore(history::OreHistory::V1_13_0(_))
    ));
    assert_eq!(as_written.value().identifier().as_str(), "demo:x");
}

#[test]
fn history_reports_the_version_of_the_struct_that_parsed_it() {
    let path = PackPath::from_static("features/scatter.json");
    let json = fixture("scatter_1_13_0.json");
    let old = Feature::parse_as_written(&path, json.as_bytes(), &cx()).unwrap();
    assert_eq!(old.value().parsed_version(), FormatVersion::new(1, 13, 0));
    let json = doc(
        "1.26.0",
        "single_block_feature",
        r#""enforce_placement_rules": true, "enforce_survivability_rules": true"#,
    );
    let new = Feature::parse_as_written(&path, json.as_bytes(), &cx()).unwrap();
    assert_eq!(new.value().parsed_version(), FormatVersion::new(1, 21, 40));
}
