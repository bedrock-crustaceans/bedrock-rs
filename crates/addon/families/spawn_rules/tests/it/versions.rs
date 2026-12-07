//! Which shape and which version a document reads as: the two chains, the version that routes a
//! file to the simplified shape, the floor, the ceiling and the missing or malformed
//! `format_version`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersionInput};
use bedrock_addon_core::versioning::{Family, RangeModel, Selection, check_chain, select};
use bedrock_addon_family_spawn_rules::{SimplifiedFamily, SpawnFamily, SpawnRules};

use crate::common::{
    closes_with, context, document, every_experiment, has_text, legacy, loads, modern, names,
    rejected, standard,
};

fn selects<F: Family>(version: &str) -> Selection {
    select::<F>(&FormatVersionInput::parse(version).expect("a version"))
}

fn engine() -> String {
    ENGINE_VERSION.to_string()
}

/// A standard document at `version` of `x:mob` in the animal pool.
fn animal(version: &str) -> String {
    document(
        version,
        r#"{"description": {"identifier": "x:mob", "population_control": "animal"}}"#,
    )
}

fn is_standard(text: &str, cx: &LoadContext) -> bool {
    matches!(loads(text, cx).value(), SpawnRules::Standard(_))
}

#[test]
fn both_families_form_a_valid_chain() {
    check_chain::<SpawnFamily>().unwrap();
    check_chain::<SimplifiedFamily>().unwrap();
}

#[test]
fn the_standard_family_selects_its_struct_from_1_8_0_up_to_the_engine() {
    assert_eq!(SpawnFamily::RANGE_MODEL, RangeModel::ClosedToEngine);
    assert_eq!(selects::<SpawnFamily>("1.7.9"), Selection::BelowFloor);
    assert_eq!(selects::<SpawnFamily>("1.8.0"), Selection::Struct(0));
    assert_eq!(selects::<SpawnFamily>("1.21.60"), Selection::Struct(0));
    assert_eq!(selects::<SpawnFamily>(&engine()), Selection::Struct(0));
    assert_eq!(selects::<SpawnFamily>("99.0.0"), Selection::Unsupported);
}

#[test]
fn the_simplified_family_selects_its_struct_from_1_21_60_below_the_engine() {
    assert_eq!(SimplifiedFamily::RANGE_MODEL, RangeModel::HalfOpenToEngine);
    assert_eq!(
        selects::<SimplifiedFamily>("1.21.50"),
        Selection::BelowFloor
    );
    assert_eq!(selects::<SimplifiedFamily>("1.21.60"), Selection::Struct(0));
    assert_eq!(
        selects::<SimplifiedFamily>(&engine()),
        Selection::Unsupported
    );
}

#[test]
fn a_beta_document_is_refused_in_every_world() {
    // Neither family has a beta struct (`Beta = Infallible`).
    let text = document("beta", r#"{"description": {"identifier": "x:mob"}}"#);
    for cx in [context(), every_experiment()] {
        let d = rejected(&text, &cx);
        assert_eq!(
            names(&d, Severity::Error),
            ["core/no_parser_for_version", "spawn_rules/failed_rules"],
            "{d:#?}"
        );
    }
}

/// The game picks the reader by `format_version` alone, in every world: a file of the standard
/// shape at 1.21.70 is read as the simplified shape, whose conditions have no
/// `minecraft:weight`, and is refused.
#[test]
fn a_standard_shape_file_at_1_21_70_is_refused_as_simplified_in_every_world() {
    let text = document(
        "1.21.70",
        r#"{"description": {"identifier": "x:mob", "population_control": "animal"}, "conditions": [{"minecraft:weight": {"default": 3}}]}"#,
    );
    for cx in [context(), every_experiment()] {
        let d = rejected(&text, &cx);
        assert_eq!(
            names(&d, Severity::Error),
            ["core/missing_required_field", "spawn_rules/failed_rules"],
            "{d:#?}"
        );
    }
}

#[test]
fn the_version_alone_selects_the_shape_in_every_world() {
    for cx in [context(), every_experiment()] {
        for version in ["1.8.0", "1.21.0", "1.21.50", "1.21.59"] {
            assert!(is_standard(&animal(version), &cx), "{version}");
        }
        for version in ["1.21.60", "1.21.70", "1.26.60"] {
            let text = document(version, r#"{"description": {"identifier": "x:mob"}}"#);
            assert!(
                matches!(loads(&text, &cx).value(), SpawnRules::Simplified(_)),
                "{version}"
            );
        }
    }
}

#[test]
fn a_standard_file_keeps_its_semantics() {
    // The game reads `[1.8.0, 1.21.60)` with its legacy parser and upgrades it lossily; we keep
    // the standard rules as they are.
    let text = legacy(
        r#"{"minecraft:weight": {"default": 3}, "minecraft:density_limit": {"surface": 2}, "minecraft:permute_type": [{"weight": 1, "entity_type": "x:a", "guaranteed_count": 1}]}"#,
    );
    let document = loads(&text, &context());
    let condition = &standard(&document).conditions.as_ref().unwrap()[0];
    assert_eq!(condition.to_spawn_rules().surface_cap, 2);
    assert_eq!(condition.to_spawn_rules().guaranteed.len(), 1);
}

#[test]
fn a_new_shape_below_1_21_60_has_its_new_keys_told_unknown() {
    let text = document(
        "1.21.0",
        r#"{"description": {"identifier": "x:mob", "population_control": "animal"}, "placement": {}, "conditions": [{"weight": 1}]}"#,
    );
    let document = loads(&text, &context());
    assert!(matches!(document.value(), SpawnRules::Standard(_)));
    assert_eq!(
        names(document.diagnostics(), Severity::Info),
        ["core/unrecognized_field", "core/unrecognized_field"]
    );
}

#[test]
fn a_missing_format_version_reads_as_1_8_0_with_an_info() {
    // The game refuses the file; we read it at the floor and tell it.
    let text = r#"{"minecraft:spawn_rules": {"description": {"identifier": "x:mob", "population_control": "animal"}}}"#;
    for cx in [context(), every_experiment()] {
        let document = loads(text, &cx);
        assert!(matches!(document.value(), SpawnRules::Standard(_)));
        assert_eq!(standard(&document).effective_version().to_string(), "1.8.0");
        assert_eq!(
            names(document.diagnostics(), Severity::Info),
            ["core/missing_format_version"]
        );
    }
}

#[test]
fn a_format_version_below_1_8_0_is_refused_and_closed_with_the_loader_s_line() {
    let d = rejected(
        &document("1.7.0", r#"{"description": {"identifier": "x:mob"}}"#),
        &context(),
    );
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/no_parser_for_version"),
            Severity::Error,
            "unsupported version: no parser available for version 1.7.0"
        ),
        "{d:#?}"
    );
    assert!(closes_with(&d, "Failed to load spawn rules"), "{d:#?}");
}

#[test]
fn a_format_version_that_is_no_version_is_refused_and_closed_with_the_loader_s_line() {
    let d = rejected(
        &document("abc", r#"{"description": {"identifier": "x:mob"}}"#),
        &context(),
    );
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/malformed_format_version"),
            Severity::Error,
            "Malformed format version"
        ),
        "{d:#?}"
    );
    assert!(closes_with(&d, "Failed to load spawn rules"));
}

#[test]
fn a_format_version_written_as_an_array_reads_as_1_8_0() {
    let text = r#"{"format_version": [1, 8, 0], "minecraft:spawn_rules": {"description": {"identifier": "x:mob", "population_control": "animal"}, "conditions": []}}"#;
    let document = loads(text, &context());
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(standard(&document).effective_version().to_string(), "1.8.0");
}

#[test]
fn a_version_below_the_floor_or_beyond_the_engine_is_refused() {
    for version in ["1.7.0", "99.0.0"] {
        let d = rejected(&modern(version, r#", "conditions": []"#), &context());
        assert_eq!(
            names(&d, Severity::Error)[0],
            "core/no_parser_for_version",
            "{version}"
        );
    }
}

#[test]
fn the_engine_version_has_no_simplified_parser() {
    let engine = engine();
    let d = rejected(&modern(&engine, r#", "conditions": []"#), &context());
    assert!(
        has_text(
            &d,
            |c| matches!(c.id(), "core/no_parser_for_version"),
            Severity::Error,
            &format!("unsupported version: no parser available for version {engine}")
        ),
        "{d:#?}"
    );
}

#[test]
fn a_version_just_below_the_engine_loads_as_simplified() {
    let below = format!(
        "{}.{}.{}",
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch - 10
    );
    let loaded = loads(&modern(&below, r#", "conditions": []"#), &context());
    assert!(matches!(loaded.value(), SpawnRules::Simplified(_)));
}
