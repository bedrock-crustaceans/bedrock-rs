//! The feature documents the game's own unit tests and server tests of 1.26.60 feed its
//! loader (the fixtures' `engine/`; the three feature-rule documents among the inputs are the
//! feature-rules tests'). Most are payload bodies of one feature type, put here in a document
//! of the format whose shape they have, with a description. Each expectation is the game's
//! load path as the family reads it: a body that loads has no warning or error; a refused one
//! names its code, severity and path.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_feature::{Feature, Surface};

use crate::common::{
    ENGINE_DOCUMENT_STARTS, HEIGHT_DIFFERENCE, SCATTER, SEARCH, SNAP, above_info, base_game,
    completed_engine_start, cx, engine_body, engine_features, engine_input,
    engine_internal_features, error_at, loads, rejects, warnings_and_errors,
};

/// The feature of `text` loads in `cx` with nothing at warning level or above.
#[track_caller]
fn loads_clean(name: &str, text: &str, cx: &bedrock_addon_core::load::LoadContext) {
    let document = loads(text, cx);
    assert_eq!(
        warnings_and_errors(document.diagnostics()),
        [],
        "{name}: {:#?}",
        document.diagnostics()
    );
}

#[test]
fn the_engine_s_features_load_without_a_warning() {
    for (name, text) in engine_features() {
        loads_clean(name, &text, &cx());
    }
}

/// The internal types `minecraft:beards_and_shavers` (`BeardAndShaverFeatureTests`,
/// "…`ValidJson`… `ValidationSucceeds`") and `minecraft:scan_surface`.
#[test]
fn the_engine_s_internal_features_load_from_a_base_game_pack() {
    for (name, _, text) in engine_internal_features() {
        loads_clean(name, &text, &base_game());
    }
}

/// "The feature uses the feature type '%s', which is considered internal and thus not
/// compatible with this engine version of the game."
#[test]
fn the_engine_s_internal_features_are_refused_from_any_other_pack() {
    for (name, key, text) in engine_internal_features() {
        assert_eq!(
            warnings_and_errors(&rejects(&text, &cx())),
            [(
                "feature/internal_type".to_owned(),
                Severity::Error,
                key.to_owned()
            )],
            "{name}"
        );
    }
}

/// The refused bodies: file, document, code and the path below the type key.
fn refused_bodies() -> Vec<(&'static str, String, &'static str, &'static str)> {
    let search = |n: &str| engine_body(n, SEARCH, "1.21.40");
    let mut out: Vec<_> = [
        ("case-1.json", "core/invalid_type", "search_volume/max/0"),
        ("case-22.json", "core/invalid_type", "search_volume/max/0"),
        ("case-50.json", "core/invalid_type", "search_volume/max/0"),
        ("case-5.json", "core/invalid_type", "search_volume/min"),
        ("case-40.json", "core/invalid_type", "search_volume/max"),
        ("case-35.json", "core/invalid_type", "search_volume"),
        ("case-13.json", "core/invalid_type", "places_feature"),
        ("case-27.json", "core/invalid_type", "places_feature"),
        ("case-41.json", "core/invalid_type", "places_feature"),
        ("case-45.json", "core/invalid_type", "places_feature"),
        ("case-23.json", "core/invalid_type", "required_successes"),
        ("case-17.json", "core/outside_range", "required_successes"),
        ("case-39.json", "core/array_too_small", "search_volume/min"),
        ("case-8.json", "core/required_child", "search_volume"),
    ]
    .into_iter()
    .map(|(name, code, at)| (name, search(name), code, at))
    .collect();
    out.extend([
        (
            "case-21.json",
            engine_body("case-21.json", SCATTER, "1.13.0"),
            "core/invalid_type",
            "project_input_to_floor",
        ),
        (
            "case-52.json",
            engine_body("case-52.json", SCATTER, "1.13.0"),
            "core/invalid_type",
            "places_feature",
        ),
        (
            "case-4.json",
            engine_body("case-4.json", SCATTER, "1.21.40"),
            "core/child_not_valid",
            "distribution/extra_field",
        ),
        (
            "case-43.json",
            engine_body("case-43.json", HEIGHT_DIFFERENCE, "1.21.40"),
            "core/required_child",
            "search_radius",
        ),
    ]);
    out
}

#[test]
fn the_engine_s_refused_bodies_name_their_one_finding() {
    for (name, text, code, at) in refused_bodies() {
        let key = [SEARCH, SCATTER, HEIGHT_DIFFERENCE]
            .into_iter()
            .find(|key| text.contains(key))
            .expect("a known type");
        assert_eq!(
            warnings_and_errors(&rejects(&text, &cx())),
            [(code.to_owned(), Severity::Error, format!("{key}/{at}"))],
            "{name}"
        );
    }
}

/// `case-26` is a `distribution` with `iterations` only: the three coordinates are required.
#[test]
fn the_engine_s_distribution_with_iterations_only_misses_its_three_coordinates() {
    let d = rejects(&engine_body("case-26.json", SCATTER, "1.21.40"), &cx());
    assert_eq!(
        warnings_and_errors(&d),
        ["x", "y", "z"].map(|c| (
            "core/required_child".to_owned(),
            Severity::Error,
            format!("{SCATTER}/distribution/{c}")
        ))
    );
}

/// The whole documents the loader refuses before any schema: a malformed text (case-12,
/// whose `identifier` has no value), no description identifier (19), an empty one (44), one
/// without a namespace (3), and a type no registry has (`test:custom_feature`, at 1.12.0, 1.13.0
/// and 2.1.0; "Could not find registered feature type that matches name '%s'").
#[test]
fn the_engine_s_refused_documents_name_their_finding() {
    for (name, code, text) in [
        (
            "case-12.json",
            "feature/invalid_json",
            "[Feature Registry] Passed in contents could not be evaluated as valid JSON in the following file: features/test.json",
        ),
        (
            "case-19.json",
            "feature/missing_identifier",
            "[Feature Registry] Missing description identifier for JSON in the following file: features/test.json",
        ),
        (
            "case-44.json",
            "feature/empty_identifier",
            "[Feature Registry] Empty description identifier for JSON in the following file: features/test.json",
        ),
        (
            "case-3.json",
            "feature/not_namespaced",
            "The feature identifier 'test_feature' should be in the format namespace:id",
        ),
        (
            "main-2.json",
            "core/unknown_payload_key",
            "Could not find registered feature type that matches name 'test:custom_feature'",
        ),
        (
            "case-15.json",
            "core/unknown_payload_key",
            "Could not find registered feature type that matches name 'test:custom_feature'",
        ),
        (
            "case-16.json",
            "core/unknown_payload_key",
            "Could not find registered feature type that matches name 'test:custom_feature'",
        ),
    ] {
        let d = rejects(&engine_input(name), &cx());
        assert_eq!(
            warnings_and_errors(&d),
            [(code.to_owned(), Severity::Error, String::new())],
            "{name}"
        );
        assert_eq!(d.iter().next().unwrap().code.to_string(), text, "{name}");
    }
}

/// Two inputs are only the start of a document whose identifier the engine's test fills in at
/// run time: alone each is malformed JSON.
#[test]
fn the_engine_s_document_starts_alone_are_malformed_json() {
    for name in ENGINE_DOCUMENT_STARTS {
        let d = rejects(&engine_input(name), &cx());
        assert_eq!(
            warnings_and_errors(&d),
            [(
                "feature/invalid_json".to_owned(),
                Severity::Error,
                String::new()
            )],
            "{name}"
        );
    }
}

/// Completed with an identifier and the three members every `single_block_feature` needs
/// (the rest of the engine's string is not in the binary), each document start loads.
#[test]
fn the_engine_s_completed_document_starts_load() {
    for name in ENGINE_DOCUMENT_STARTS {
        loads_clean(name, &completed_engine_start(name), &cx());
    }
}

/// The engine's `snap_to_surface_feature` body `case-<n>` as a document of `version`.
fn engine_snap(n: u32, version: &str) -> String {
    engine_body(&format!("case-{n}.json"), SNAP, version)
}

#[test]
fn the_engine_s_vertical_search_range_snap_bodies_load_at_1_26_40() {
    for n in [2, 6, 24, 34] {
        let document = loads(&engine_snap(n, "1.26.40"), &cx());
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "case-{n}: {:#?}",
            document.diagnostics()
        );
    }
}

#[test]
fn the_engine_s_search_range_snap_body_loads_at_1_26_50() {
    let document = loads(&engine_snap(10, "1.26.50"), &cx());
    let Feature::SnapToSurface(snap) = document.value() else {
        panic!("not a snap feature");
    };
    assert_eq!(snap.surface, Some(Surface::Ceiling));
}

#[test]
fn the_engine_s_snap_body_without_a_range_misses_search_range() {
    let d = rejects(&engine_snap(30, "1.26.50"), &cx());
    error_at(&d, "core/required_child", "search_range");
}
