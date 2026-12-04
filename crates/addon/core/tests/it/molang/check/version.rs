//! Version sources that act in the compile: the object form's own version, the pack's, and a
//! constant.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::molang::{
    self, Admission, LanguageMessage, Molang, MolangCheck, MolangFieldSpec, MolangOutcome,
    MolangSource, MolangVersion, MolangVersionSource, RawVersion, ReaderKind, Side,
};

use super::common::*;

/// Scatter parameters compile at the pack's version even in the object form; other fields
/// compile an object form at its own.
#[test]
fn scatter_parameters_ignore_the_object_version() {
    let object = MolangSource::object("q.block_property('a')", 3);
    let cx = pack(1, 21, 100);
    let check = MolangCheck::new();
    let mut diagnostics = Diagnostics::default();
    let own = check.check_source(
        &object,
        &CEREAL,
        Side::Server,
        &cx,
        &location("x"),
        &mut diagnostics,
    );
    assert_eq!(own, MolangOutcome::Ok, "{diagnostics:?}");
    let scatter = MolangFieldSpec {
        version: MolangVersionSource::PackIgnoringObject,
        ..CEREAL
    };
    let ignoring = check.check_source(
        &object,
        &scatter,
        Side::Server,
        &cx,
        &location("x"),
        &mut diagnostics,
    );
    assert!(matches!(ignoring, MolangOutcome::Failed(_)));
    assert_eq!(messages(&diagnostics)[0], LanguageMessage::QueryUnresolved);
}

/// Block files: the constant 13 for strings, and an object form keeps its own version.
#[test]
fn a_block_object_form_keeps_its_own_version() {
    let spec = MolangFieldSpec {
        version: MolangVersionSource::Constant(MolangVersion::V13),
        ..CEREAL
    };
    let cx = pack(1, 16, 0);
    let mut string = Molang::Expr(MolangSource::string_without_context(
        "q.block_property('a')",
    ));
    molang::settle(&mut string, spec.reader, spec.version.resolve(&cx)).unwrap();
    let object = Molang::Expr(MolangSource::object("q.block_property('a')", 3));
    let check = MolangCheck::new();
    let mut diagnostics = Diagnostics::default();
    assert!(matches!(
        check.check(
            &string,
            &spec,
            Side::Server,
            &cx,
            &location("x"),
            &mut diagnostics
        ),
        MolangOutcome::Failed(_)
    ));
    let mut diagnostics = Diagnostics::default();
    assert_eq!(
        check.check(
            &object,
            &spec,
            Side::Server,
            &cx,
            &location("x"),
            &mut diagnostics
        ),
        MolangOutcome::Ok
    );
}

/// Biome `height_range` compiles at version 1: `&&` / `||` with the precedence of 0.
#[test]
fn a_constant_version_reaches_the_compile() {
    let spec = MolangFieldSpec {
        reader: ReaderKind::BiomeHeightRange,
        version: MolangVersionSource::Constant(MolangVersion::V1),
        admission: Admission::WorldGen,
        ..CEREAL
    };
    let cx = pack(1, 21, 100);
    let mut value = Molang::Expr(MolangSource::string_without_context("1"));
    molang::settle(&mut value, spec.reader, spec.version.resolve(&cx)).unwrap();
    assert_eq!(
        value.source().unwrap().raw_version(),
        Some(RawVersion::from(MolangVersion::V1))
    );
    let check = MolangCheck::new();
    let mut diagnostics = Diagnostics::default();
    assert_eq!(
        check.check(
            &value,
            &spec,
            Side::Server,
            &cx,
            &location("height_range"),
            &mut diagnostics
        ),
        MolangOutcome::Ok
    );
    // No "made without its load context" lint: every source carries its version.
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}
