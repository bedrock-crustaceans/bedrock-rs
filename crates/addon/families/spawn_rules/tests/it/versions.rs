//! Which shape and which version a document reads as: the two chains, the experiment that routes
//! a file to the simplified shape, the floor, the ceiling and the missing or malformed
//! `format_version`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    Family, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_spawn_rules::{
    SimplifiedFamily, SimplifiedHistory, SpawnFamily, SpawnHistory, SpawnRules,
};

use crate::common::{
    REGISTERED, closes_with, context, document, experiment, has_text, legacy, loads, modern, names,
    paths, rejected, standard, with,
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
fn each_chain_has_one_struct_at_its_floor() {
    assert_eq!(
        <SpawnHistory as VersionChain<SpawnFamily>>::VERSIONS,
        [FormatVersion::new(1, 8, 0)]
    );
    assert_eq!(
        <SimplifiedHistory as VersionChain<SimplifiedFamily>>::VERSIONS,
        [FormatVersion::new(1, 21, 60)]
    );
}

#[test]
fn neither_chain_has_a_beta() {
    const { assert!(!<SpawnHistory as VersionChain<SpawnFamily>>::HAS_BETA) };
    const { assert!(!<SimplifiedHistory as VersionChain<SimplifiedFamily>>::HAS_BETA) };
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
fn a_beta_document_is_refused_in_both_shapes() {
    // Neither family has a beta struct (`Beta = Infallible`).
    let text = document("beta", r#"{"description": {"identifier": "x:mob"}}"#);
    for cx in [context(), experiment()] {
        let d = rejected(&text, &cx);
        assert_eq!(
            names(&d, Severity::Error),
            ["core/no_parser_for_version", "spawn_rules/failed_rules"],
            "{d:#?}"
        );
    }
}

#[test]
fn without_the_experiment_every_version_reads_as_standard() {
    for text in [
        animal("1.8.0"),
        animal("1.21.60"),
        animal(&engine()),
        modern("1.21.60", REGISTERED),
    ] {
        assert!(is_standard(&text, &context()), "{text}");
    }
}

#[test]
fn with_the_experiment_a_1_21_60_document_reads_as_simplified() {
    let text = document("1.21.60", r#"{"description": {"identifier": "x:mob"}}"#);
    assert!(matches!(
        loads(&text, &experiment()).value(),
        SpawnRules::Simplified(_)
    ));
}

#[test]
fn with_the_experiment_a_document_below_1_21_60_reads_as_standard() {
    for version in ["1.8.0", "1.21.0", "1.21.50"] {
        assert!(is_standard(&animal(version), &experiment()), "{version}");
    }
}

#[test]
fn a_standard_file_under_the_experiment_keeps_its_semantics() {
    // The game reads `[1.8.0, 1.21.60)` with its legacy parser and upgrades it lossily; we keep
    // the standard rules as they are.
    let text = legacy(
        r#"{"minecraft:weight": {"default": 3}, "minecraft:density_limit": {"surface": 2}, "minecraft:permute_type": [{"weight": 1, "entity_type": "x:a", "guaranteed_count": 1}]}"#,
    );
    let document = loads(&text, &experiment());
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
    let document = loads(&text, &experiment());
    assert!(matches!(document.value(), SpawnRules::Standard(_)));
    assert_eq!(
        names(document.diagnostics(), Severity::Info),
        ["core/unrecognized_field", "core/unrecognized_field"]
    );
}

#[test]
fn the_new_shape_without_the_experiment_has_its_new_keys_told_unknown() {
    // The game never looks at `placement` or the unprefixed keys; we tell them.
    let off = loads(&modern("1.21.60", REGISTERED), &context());
    let mut unknown = paths(&with(off.diagnostics(), |c| {
        matches!(c.id(), "core/unrecognized_field")
    }));
    unknown.sort();
    assert_eq!(
        unknown,
        [
            "minecraft:spawn_rules/conditions/0/weight",
            "minecraft:spawn_rules/placement",
        ]
    );
}

#[test]
fn the_new_shape_without_the_experiment_lacks_a_population_control() {
    // The missing pool leaves the rules unregistered.
    let off = loads(&modern("1.21.60", REGISTERED), &context());
    assert!(
        names(off.diagnostics(), Severity::Info).contains(&"core/missing_required_field"),
        "{:#?}",
        off.diagnostics()
    );
}

#[test]
fn a_missing_format_version_reads_as_1_8_0_with_an_info() {
    // The game refuses the file; we read it at the floor and tell it.
    let text = r#"{"minecraft:spawn_rules": {"description": {"identifier": "x:mob", "population_control": "animal"}}}"#;
    for cx in [context(), experiment()] {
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
fn a_version_below_the_floor_or_beyond_the_engine_is_refused_under_the_experiment() {
    for version in ["1.7.0", "99.0.0"] {
        let d = rejected(&modern(version, r#", "conditions": []"#), &experiment());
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
    let d = rejected(&modern(&engine, r#", "conditions": []"#), &experiment());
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
    let loaded = loads(&modern(&below, r#", "conditions": []"#), &experiment());
    assert!(matches!(loaded.value(), SpawnRules::Simplified(_)));
}
