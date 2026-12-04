//! Each failure rule of a field, as the game's own unit tests exercise it: kept and logged,
//! rejecting the document, dropping the entry, replaced by a constant, and the severity and
//! `kept` of the rejection.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{
    Admission, BLOCK_STATE_QUERIES, LanguageMessage, MolangFailure, MolangFieldSpec, MolangOutcome,
    MolangVersionSource, OpsRule, ReaderKind, Side,
};

use super::common::*;

/// `StringExpressionNodeJsonWithInvalidMolang_ParseJson_HitContentError`: a cereal field with an
/// invalid expression loads and logs.
#[test]
fn a_cereal_field_with_invalid_molang_is_kept_and_logged() {
    let checked = check(
        "query.test_invalid_molang",
        &CEREAL,
        Side::Server,
        &pack(1, 21, 100),
    );
    assert_eq!(
        checked.outcome,
        MolangOutcome::Failed(MolangFailure::KeepLogged)
    );
    // Vanilla's test asserts the log holds "unrecognized token"; the lexer logs the unresolved
    // query first.
    assert_eq!(
        messages(&checked.diagnostics),
        [
            LanguageMessage::QueryUnresolved,
            LanguageMessage::UnrecognizedToken
        ]
    );
    assert_eq!(
        invalid_molang(&checked.diagnostics),
        [
            ("query.test_invalid_molang", Severity::Error),
            ("query.test_invalid_molang", Severity::Error)
        ]
    );
}

/// The restricted options of a legacy block permutation condition: block-state queries only, no
/// assignment or random, rejecting the document.
const RESTRICTED_BLOCK_CONDITION: MolangFieldSpec = MolangFieldSpec {
    admission: Admission::Only(BLOCK_STATE_QUERIES),
    ops: OpsRule::NoAssignmentsOrRandom,
    on_failure: MolangFailure::RejectDocument,
    ..CEREAL
};

/// Legacy block permutation conditions: below 1.19.70 a condition the restricted options reject
/// is compiled again unrestricted (family code calls the check twice); from 1.19.70 the block is
/// not registered. The restricted options refuse a query outside the block states either side
/// of 1.19.70.
#[test]
fn a_restricted_legacy_block_condition_refuses_a_query_outside_the_block_states() {
    assert!(matches!(
        check(
            "q.is_baby",
            &RESTRICTED_BLOCK_CONDITION,
            Side::Server,
            &pack(1, 19, 60)
        )
        .outcome,
        MolangOutcome::Failed(_)
    ));
    assert_eq!(
        check(
            "q.is_baby",
            &RESTRICTED_BLOCK_CONDITION,
            Side::Server,
            &pack(1, 19, 70)
        )
        .outcome,
        MolangOutcome::Failed(MolangFailure::RejectDocument)
    );
}

/// The second, unrestricted compile of a legacy block condition takes any query.
#[test]
fn an_unrestricted_legacy_block_condition_takes_any_query() {
    let unrestricted = MolangFieldSpec {
        on_failure: MolangFailure::RejectDocument,
        ..CEREAL
    };
    assert_eq!(
        check("q.is_baby", &unrestricted, Side::Server, &pack(1, 19, 60)).outcome,
        MolangOutcome::Ok
    );
}

/// A render controller field: schema-validated, its entry dropped on failure.
const RENDER_CONTROLLER: MolangFieldSpec = MolangFieldSpec {
    reader: ReaderKind::SchemaValidated,
    on_failure: MolangFailure::DropEntry,
    ..CEREAL
};

/// A render controller whose expression fails is dropped.
#[test]
fn a_render_controller_entry_is_dropped() {
    assert_eq!(
        check("1 +", &RENDER_CONTROLLER, Side::Client, &pack(1, 21, 100)).outcome,
        MolangOutcome::Failed(MolangFailure::DropEntry)
    );
}

/// A render controller expression that uses arrays is valid.
#[test]
fn a_render_controller_expression_may_use_arrays() {
    let arrays = check(
        "array.skins[q.variant]",
        &RENDER_CONTROLLER,
        Side::Client,
        &pack(1, 21, 100),
    );
    assert_eq!(arrays.outcome, MolangOutcome::Ok);
    assert!(arrays.diagnostics.is_empty(), "{:?}", arrays.diagnostics);
}

/// An animation controller transition that fails is replaced by 0.
#[test]
fn a_controller_transition_is_replaced_by_zero() {
    let spec = MolangFieldSpec {
        reader: ReaderKind::SchemaValidated,
        version: MolangVersionSource::ControllerBackCompat,
        on_failure: MolangFailure::ReplaceWith(0.0),
        ..CEREAL
    };
    assert_eq!(
        check("v.x +", &spec, Side::Client, &pack(1, 21, 100)).outcome,
        MolangOutcome::Failed(MolangFailure::ReplaceWith(0.0))
    );
}

/// Controller `on_entry` / `on_exit` report a rejection as a warning.
#[test]
fn a_field_can_report_rejections_as_warnings() {
    let spec = MolangFieldSpec {
        error_severity: Severity::Warning,
        ..CEREAL
    };
    let checked = check("1 +", &spec, Side::Client, &pack(1, 21, 100));
    assert_eq!(
        invalid_molang(&checked.diagnostics),
        [("1 +", Severity::Warning)]
    );
}

/// A field whose parser lines the game logs at content-log error level and goes on past
/// (the content log at level 3, error class) reports its rejection as a kept error: at `Error`,
/// `kept`, rejecting nothing.
#[test]
fn a_kept_field_reports_its_rejection_as_a_kept_error() {
    let kept = MolangFieldSpec {
        on_failure: MolangFailure::ReplaceWith(0.0),
        error_kept: true,
        ..CEREAL
    };
    let checked = check("1 +", &kept, Side::Client, &pack(1, 21, 100));
    assert_eq!(
        checked.outcome,
        MolangOutcome::Failed(MolangFailure::ReplaceWith(0.0))
    );
    let errors: Vec<(Severity, bool)> = checked
        .diagnostics
        .iter()
        .filter(|d| d.code.id() == "core/invalid_molang")
        .map(|d| (d.severity, d.kept))
        .collect();
    assert!(!errors.is_empty());
    assert!(
        errors.iter().all(|&e| e == (Severity::Error, true)),
        "the parser's lines are not kept errors: {errors:?}"
    );
    assert!(!checked.diagnostics.has_errors());
}

/// A field without the kept flag reports its rejection as an error that rejects.
#[test]
fn a_field_not_kept_reports_its_rejection_as_a_rejecting_error() {
    let rejecting = check("1 +", &CEREAL, Side::Client, &pack(1, 21, 100));
    assert!(rejecting.diagnostics.has_errors());
}
