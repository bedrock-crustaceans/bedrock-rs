//! The empty-text rule: an empty text and an object form at version -1, cleared or compiled.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::molang::{
    EmptyRule, LanguageMessage, MolangCheck, MolangFieldSpec, MolangOutcome, MolangSource,
    MolangVersion, MolangVersionSource, Side,
};

use super::common::*;

/// Every cereal field (the default spec): an empty text is cleared without a compile or a log.
#[test]
fn a_cereal_field_clears_an_empty_text_without_a_compile() {
    assert_eq!(MolangFieldSpec::DEFAULT.empty, EmptyRule::NoExpression);
    let check = MolangCheck::new();
    let cx = pack(1, 21, 100);
    let mut diagnostics = Diagnostics::default();
    let outcome = check.check_source(
        &MolangSource::string("", 13),
        &CEREAL,
        Side::Server,
        &cx,
        &location("on_death"),
        &mut diagnostics,
    );
    assert_eq!(outcome, MolangOutcome::NoExpression);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert!(check.cache().is_empty());
}

/// A cereal field compiles an object form at version −1, at −1 (the game's Molang loading
/// rules), where no query resolves: the expression compiles and is rejected.
#[test]
fn a_cereal_field_compiles_an_object_form_at_minus_one() {
    let check = MolangCheck::new();
    let cx = pack(1, 21, 100);
    let mut diagnostics = Diagnostics::default();
    let outcome = check.check_source(
        &MolangSource::object("q.is_baby", -1),
        &CEREAL,
        Side::Server,
        &cx,
        &location("on_death"),
        &mut diagnostics,
    );
    assert!(matches!(outcome, MolangOutcome::Failed(_)));
    assert_eq!(messages(&diagnostics)[0], LanguageMessage::QueryUnresolved);
    assert_eq!(check.cache().len(), 1);
}

/// Block files: an empty text and an object form at version −1 are both no expression.
#[test]
fn a_block_field_clears_an_empty_text_and_minus_one() {
    let check = MolangCheck::new();
    let spec = MolangFieldSpec {
        version: MolangVersionSource::Constant(MolangVersion::V13),
        empty: EmptyRule::BlockNoExpression,
        ..CEREAL
    };
    let cx = pack(1, 21, 100);
    for source in [
        MolangSource::string("", 13),
        MolangSource::object("q.x", -1),
    ] {
        let mut diagnostics = Diagnostics::default();
        let outcome = check.check_source(
            &source,
            &spec,
            Side::Server,
            &cx,
            &location("condition"),
            &mut diagnostics,
        );
        assert_eq!(outcome, MolangOutcome::NoExpression, "{source:?}");
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }
    assert!(check.cache().is_empty());
}

/// A field whose loader parses the string itself and compiles an empty text.
const COMPILES_EMPTY: MolangFieldSpec = MolangFieldSpec {
    empty: EmptyRule::Compile,
    ..CEREAL
};

/// A loader that parses the string itself compiles an empty text: rejected with #1 from version 4.
#[test]
fn an_empty_text_is_rejected_when_compiled() {
    let checked = check("", &COMPILES_EMPTY, Side::Server, &pack(1, 21, 100));
    assert!(matches!(checked.outcome, MolangOutcome::Failed(_)));
    assert_eq!(messages(&checked.diagnostics), [LanguageMessage::NoTokens]);
}

/// Below version 4 the rejection carries only an info lint (molang's own).
#[test]
fn an_empty_text_compiled_below_version_4_carries_only_an_information() {
    let checked = check("", &COMPILES_EMPTY, Side::Server, &pack(1, 16, 0));
    assert!(matches!(checked.outcome, MolangOutcome::Failed(_)));
    assert!(invalid_molang(&checked.diagnostics).is_empty());
    let found: Vec<(&str, Severity)> = checked
        .diagnostics
        .iter()
        .map(|d| (d.code.id(), d.severity))
        .collect();
    assert_eq!(found, [("core/molang_lint", Severity::Info)]);
}
