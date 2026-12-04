//! What the compile-check tests share: a pack context, a field location, a check of one text
//! under a spec, and the findings sorted by kind.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Diagnostics, Location, Severity, codes};
use bedrock_addon_core::molang::{
    DiagCode, ExperimentMask, LanguageMessage, MolangCheck, MolangContext, MolangFieldSpec,
    MolangOutcome, MolangSource, Side,
};
use bedrock_addon_core::version::{FormatVersionInput, MinEngineVersion};
use bedrock_addon_json::JsonPath;

/// A pack at `major.minor.patch`, its documents at 1.21.0.
pub fn pack(major: u16, minor: u16, patch: u16) -> MolangContext {
    MolangContext::new(
        Some(&MinEngineVersion::new(major, minor, patch)),
        ExperimentMask::empty(),
        &FormatVersionInput::parse("1.21.0").unwrap(),
        None,
    )
}

pub fn location(member: &str) -> Location {
    let mut path = JsonPath::new();
    path.push("minecraft:toy");
    path.push(member);
    Location::new(None, None, path, None)
}

/// A string source at the context's pack version, as pass 1 leaves it.
pub fn source(text: &str, cx: &MolangContext) -> MolangSource {
    MolangSource::string(text, cx.pack)
}

pub struct Checked {
    pub outcome: MolangOutcome,
    pub diagnostics: Diagnostics,
}

pub fn check_with(
    check: &MolangCheck,
    text: &str,
    spec: &MolangFieldSpec,
    side: Side,
    cx: &MolangContext,
) -> Checked {
    let mut diagnostics = Diagnostics::default();
    let outcome = check.check_source(
        &source(text, cx),
        spec,
        side,
        cx,
        &location("field"),
        &mut diagnostics,
    );
    Checked {
        outcome,
        diagnostics,
    }
}

pub fn check(text: &str, spec: &MolangFieldSpec, side: Side, cx: &MolangContext) -> Checked {
    check_with(&MolangCheck::new(), text, spec, side, cx)
}

/// The language messages of the findings, in order.
pub fn messages(diagnostics: &Diagnostics) -> Vec<LanguageMessage> {
    diagnostics
        .iter()
        .filter_map(|d| match d.detail.as_deref() {
            Some(DiagnosticDetail::Molang(m)) => m.language_message(),
            _ => None,
        })
        .collect()
}

pub fn invalid_molang(diagnostics: &Diagnostics) -> Vec<(&str, Severity)> {
    diagnostics
        .iter()
        .filter_map(|d| {
            let expression = d.code.args_of(&codes::INVALID_MOLANG)?;
            Some((expression[0].as_str(), d.severity))
        })
        .collect()
}

/// The lints of `text` compiled for `side` in a 1.21.130 pack: molang's code and the crate's
/// severity.
pub fn lints_of(text: &str, side: Side) -> Vec<(DiagCode, Severity)> {
    let checked = check(text, &CEREAL, side, &pack(1, 21, 130));
    assert_eq!(checked.outcome, MolangOutcome::Ok, "{text}");
    checked
        .diagnostics
        .iter()
        .filter(|d| d.code.id() == "core/molang_lint")
        .filter_map(|d| match d.detail.as_deref() {
            Some(DiagnosticDetail::Molang(m)) => Some((m.code(), d.severity)),
            _ => None,
        })
        .collect()
}

pub const CEREAL: MolangFieldSpec = MolangFieldSpec::DEFAULT;
