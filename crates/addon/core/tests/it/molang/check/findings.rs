//! The findings of the check: their line and detail, the fields of a document walk that did
//! not pass, and list elements at their indices.

use bedrock_addon_core::diagnostic::{Diagnostic, DiagnosticDetail, Diagnostics};
use bedrock_addon_core::molang::{
    self, LanguageMessage, Molang, MolangCheck, MolangFailure, MolangFieldSpec, MolangOutcome,
    MolangSource, MolangVisitor, ReaderKind, Side,
};
use bedrock_addon_core::schema::{Schema, read_value};
use bedrock_addon_json::from_str_jsonc;

use super::common::*;

/// The content-log line is vanilla's scope chain `<member> | <expression> | <message>`, and
/// the detail carries the compiler's diagnostic.
#[test]
fn a_finding_is_at_the_fields_path_with_the_compilers_detail() {
    let checked = check("1 +", &CEREAL, Side::Server, &pack(1, 21, 100));
    let [finding] = checked.diagnostics.iter().collect::<Vec<&Diagnostic>>()[..] else {
        panic!("{:?}", checked.diagnostics);
    };
    let Some(DiagnosticDetail::Molang(detail)) = finding.detail.as_deref() else {
        panic!("a Molang detail");
    };
    assert_eq!(
        detail.language_message(),
        Some(LanguageMessage::BinaryAtEnd)
    );
    assert_eq!(
        finding.to_string(),
        format!("[error] minecraft:toy/field | 1 + | {detail}")
    );
}

/// A constant or a bool is not compiled.
#[test]
fn a_constant_or_a_bool_is_not_compiled() {
    let check = MolangCheck::new();
    let cx = pack(1, 21, 100);
    let mut diagnostics = Diagnostics::default();
    for value in [Molang::Const(1.0), Molang::Bool(true)] {
        assert_eq!(
            check.check(
                &value,
                &CEREAL,
                Side::Server,
                &cx,
                &location("x"),
                &mut diagnostics
            ),
            MolangOutcome::Ok
        );
    }
    assert!(check.cache().is_empty());
}

#[derive(Debug, Schema)]
#[schema(molang_with = toy_document_molang)]
struct ToyDocument {
    condition: Molang,
    scripts: Vec<MolangSource>,
    data: Option<molang::MolangList>,
}

const SCRIPT: MolangFieldSpec = MolangFieldSpec {
    on_failure: MolangFailure::DropEntry,
    ..CEREAL
};

const DATA: MolangFieldSpec = MolangFieldSpec {
    reader: ReaderKind::ScalarOrArray,
    ..CEREAL
};

/// `ToyDocument`'s Molang walk.
fn toy_document_molang(this: &mut ToyDocument, visitor: &mut MolangVisitor<'_>) {
    visitor.field("condition", &CEREAL, &mut this.condition);
    visitor.field("scripts", &SCRIPT, &mut this.scripts);
    visitor.field("data", &DATA, &mut this.data);
}

/// A toy document with a script and a list element that fail, checked field by field, with the
/// fields that did not pass and the findings.
fn checked_fields() -> (Vec<(String, MolangOutcome)>, Diagnostics) {
    let mut document: ToyDocument = read_value(
        &from_str_jsonc(
            r#"{"condition": "q.is_baby", "scripts": ["v.x = 1;", "v.y = ;"], "data": [1, "1 +"]}"#,
        )
        .unwrap(),
    )
    .unwrap();
    let cx = pack(1, 21, 100);
    let base = location("root");
    let mut diagnostics = Diagnostics::default();
    let pass = molang::pass_one(&mut document, &cx, &base, &mut diagnostics);
    assert_eq!(pass.failed, 0);
    let outcomes = molang::check_fields(
        &mut document,
        &MolangCheck::new(),
        Side::Server,
        &cx,
        &base,
        &mut diagnostics,
    );
    let found: Vec<(String, MolangOutcome)> = outcomes
        .into_iter()
        .map(|o| (o.path.to_string(), o.outcome))
        .collect();
    (found, diagnostics)
}

#[test]
fn check_fields_returns_the_fields_that_did_not_pass() {
    let (found, _) = checked_fields();
    assert_eq!(
        found,
        [
            (
                "minecraft:toy/root/scripts/1".to_owned(),
                MolangOutcome::Failed(MolangFailure::DropEntry)
            ),
            (
                "minecraft:toy/root/data".to_owned(),
                MolangOutcome::Failed(MolangFailure::KeepLogged)
            ),
        ]
    );
}

/// A list element's findings are at its index (vanilla logs a failing element by itself).
#[test]
fn a_list_element_s_findings_are_at_its_index() {
    let (_, diagnostics) = checked_fields();
    let mut paths: Vec<String> = diagnostics
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    paths.dedup();
    assert_eq!(
        paths,
        ["minecraft:toy/root/scripts/1", "minecraft:toy/root/data/1"]
    );
}

/// Nested list elements are reported at their full index path.
#[test]
fn a_nested_list_element_is_reported_at_its_indices() {
    let cx = pack(1, 21, 100);
    let list = molang::MolangList::Many(vec![
        molang::MolangList::One(Molang::Const(1.0)),
        molang::MolangList::Many(vec![molang::MolangList::One(Molang::Expr(source(
            "1 +", &cx,
        )))]),
    ]);
    let mut diagnostics = Diagnostics::default();
    let outcome = MolangCheck::new().check_list(
        &list,
        &DATA,
        Side::Server,
        &cx,
        &location("data"),
        &mut diagnostics,
    );
    assert_eq!(outcome, MolangOutcome::Failed(MolangFailure::KeepLogged));
    let paths: Vec<String> = diagnostics
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(paths, ["minecraft:toy/data/1/0"]);
}
