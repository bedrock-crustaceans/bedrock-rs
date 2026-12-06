//! The public surface of `molang`: the molang re-exports at their one
//! path, the `Molang` alias, `MolangList`, the crate itself at `molang::molang`, and, with the
//! `molang` feature, `MolangCheck` and the compile items.

use bedrock_addon_core::molang::{
    Molang, MolangSource, MolangValueRepr, MolangVersion, RawVersion, Side, SourceForm,
};

/// `Molang` is a name for molang's type, not a second type.
#[test]
fn molang_is_the_crates_value_repr() {
    let value: Molang = MolangValueRepr::Const(1.0);
    let same: molang::json::MolangValueRepr = value;
    assert_eq!(same, Molang::Const(1.0));
}

/// The module re-exports the crate itself.
#[test]
fn the_module_reexports_the_molang_crate() {
    let source: bedrock_addon_core::molang::molang::json::MolangSource =
        MolangSource::string("q.x", 13);
    assert_eq!(
        source.form(),
        SourceForm::String {
            context_version: Some(RawVersion(13))
        }
    );
}

#[cfg(feature = "molang")]
#[test]
fn the_reexported_check_rejects_an_invalid_expression() {
    use bedrock_addon_core::molang::{CheckDecision, CheckOptions, CompileOptions};
    let checked = bedrock_addon_core::molang::check(
        &MolangSource::string("1 +", 13),
        &CheckOptions::new(CompileOptions::server(MolangVersion::LATEST)),
    );
    assert_eq!(checked.decision(), CheckDecision::Rejected);
}

#[cfg(feature = "molang")]
#[test]
fn the_reexported_compile_compiles_a_valid_expression() {
    use bedrock_addon_core::molang::{CompileOptions, compile_source};
    let compiled = compile_source(
        &MolangSource::string("1 + 1", 13),
        &CompileOptions::server(MolangVersion::LATEST),
    );
    assert!(compiled.is_success());
}

/// The standard catalogues and an empty cache.
#[cfg(feature = "molang")]
#[test]
fn a_default_molang_check_has_the_standard_catalogues_and_an_empty_cache() {
    use bedrock_addon_core::molang::MolangCheck;
    let check = MolangCheck::default();
    assert!(check.cache().is_empty());
    assert_eq!(check.catalog(Side::Client).side(), Side::Client);
}
