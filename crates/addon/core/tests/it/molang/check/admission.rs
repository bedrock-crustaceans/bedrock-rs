//! Allow-lists and operation sets: which queries resolve and which operations a field takes.

use std::sync::Arc;

use bedrock_addon_core::molang::{
    self, Admission, BLOCK_STATE_QUERIES, CompileCache, LanguageMessage, MolangCheck,
    MolangFieldSpec, MolangOutcome, OpsRule, PROPERTY_DEFAULT_QUERIES, ReaderKind, Side,
};

use super::common::*;

const PROPERTY_DEFAULT: MolangFieldSpec = MolangFieldSpec {
    reader: ReaderKind::SchemaValidated,
    admission: Admission::Only(PROPERTY_DEFAULT_QUERIES),
    ops: OpsRule::NoAssignments,
    ..MolangFieldSpec::DEFAULT
};

const BLOCK_CONDITION: MolangFieldSpec = MolangFieldSpec {
    admission: Admission::Only(BLOCK_STATE_QUERIES),
    ops: OpsRule::NoAssignmentsOrRandom,
    ..MolangFieldSpec::DEFAULT
};

#[test]
fn a_query_outside_the_allow_list_does_not_resolve() {
    let cx = pack(1, 21, 100);
    for spec in [PROPERTY_DEFAULT, BLOCK_CONDITION] {
        let checked = check("q.is_baby", &spec, Side::Server, &cx);
        assert!(matches!(checked.outcome, MolangOutcome::Failed(_)));
        assert_eq!(
            messages(&checked.diagnostics)[0],
            LanguageMessage::QueryUnresolved
        );
        assert_eq!(LanguageMessage::QueryUnresolved.id(), "E05");
    }
}

#[test]
fn a_query_on_the_allow_list_resolves() {
    let cx = pack(1, 21, 100);
    assert_eq!(
        check(
            "q.had_component_group('baby')",
            &PROPERTY_DEFAULT,
            Side::Server,
            &cx
        )
        .outcome,
        MolangOutcome::Ok
    );
    assert_eq!(
        check(
            "q.block_state('demo:lit') == 1",
            &BLOCK_CONDITION,
            Side::Server,
            &cx
        )
        .outcome,
        MolangOutcome::Ok
    );
}

#[test]
fn random_is_allowed_in_a_property_default_but_not_in_a_block_condition() {
    let cx = pack(1, 21, 100);
    assert_eq!(
        check("math.random(0, 1)", &PROPERTY_DEFAULT, Side::Server, &cx).outcome,
        MolangOutcome::Ok
    );
    let checked = check("math.random(0, 1)", &BLOCK_CONDITION, Side::Server, &cx);
    assert!(matches!(checked.outcome, MolangOutcome::Failed(_)));
    assert_eq!(
        messages(&checked.diagnostics),
        [LanguageMessage::OperationNotAllowed]
    );
    assert_eq!(LanguageMessage::OperationNotAllowed.id(), "E21");
}

#[test]
fn an_assignment_is_allowed_in_neither() {
    let cx = pack(1, 21, 100);
    for spec in [PROPERTY_DEFAULT, BLOCK_CONDITION] {
        let checked = check("v.x = 1;", &spec, Side::Server, &cx);
        assert!(matches!(checked.outcome, MolangOutcome::Failed(_)));
        assert_eq!(
            messages(&checked.diagnostics),
            [LanguageMessage::OperationNotAllowed]
        );
    }
}

/// Assignments stay allowed where random and die rolls are not (an atomic client entity's
/// `initialize` and `pre_animation`).
#[test]
fn no_random_keeps_assignments_and_refuses_every_random_operation() {
    const NO_RANDOM: MolangFieldSpec = MolangFieldSpec {
        ops: OpsRule::NoRandom,
        ..MolangFieldSpec::DEFAULT
    };
    let cx = pack(1, 21, 100);
    assert_eq!(
        check("v.x = 1;", &NO_RANDOM, Side::Client, &cx).outcome,
        MolangOutcome::Ok
    );
    for random in [
        "v.x = math.random(0, 1);",
        "v.x = math.random_integer(0, 5);",
        "v.x = math.die_roll(2, 0, 1);",
        "v.x = math.die_roll_integer(2, 0, 5);",
    ] {
        let checked = check(random, &NO_RANDOM, Side::Client, &cx);
        assert!(
            matches!(checked.outcome, MolangOutcome::Failed(_)),
            "{random}"
        );
        assert_eq!(
            messages(&checked.diagnostics),
            [LanguageMessage::OperationNotAllowed],
            "{random}"
        );
    }
}

/// The two allow-lists name queries the standard catalogues declare.
#[test]
fn the_allow_lists_name_queries_the_standard_catalogues_declare() {
    let check = MolangCheck::new();
    for side in [Side::Server, Side::Client] {
        for names in [BLOCK_STATE_QUERIES, PROPERTY_DEFAULT_QUERIES] {
            molang::QueryAllowList::new(check.catalog(side), names).expect("declared");
        }
    }
}

/// A check over catalogues that do not declare the allow-lists' queries is refused.
#[test]
fn a_check_over_catalogues_without_the_allow_listed_queries_is_refused() {
    let empty = molang::QueryCatalog::new(Side::Server, []).unwrap();
    assert!(
        MolangCheck::with_catalogs(empty.clone(), empty, Arc::new(CompileCache::new())).is_err()
    );
}
