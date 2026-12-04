//! What the recipe stack tests share: the family's fixture files and the matchers that
//! find a finding by its game sentence.

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{CodeMeta, Diagnostic, Diagnostics, Severity};

/// The fixture directory of the family, which the family's crate owns.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/recipe")
}

/// The bytes of fixture `name`.
pub fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixtures().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The recipe family's definition a finding was raised on, if it was.
fn recipe_def(diagnostic: &Diagnostic) -> Option<&'static CodeMeta> {
    let code = &diagnostic.code;
    bedrock_addon_family_recipe::codes::ALL
        .iter()
        .find(|meta| meta.id() == code.id())
        .copied()
}

/// The game sentence of a finding of a recipe definition, `{}` where each argument goes.
pub fn template(diagnostic: &Diagnostic) -> Option<&'static str> {
    recipe_def(diagnostic)?.game_template()
}

/// The arguments of a finding of a recipe definition.
pub fn args(diagnostic: &Diagnostic) -> Vec<String> {
    match recipe_def(diagnostic) {
        Some(_) => diagnostic.code.args().to_vec(),
        None => Vec::new(),
    }
}

/// The findings whose vanilla text has `template`. A finding raised on a worded definition
/// carries the sentence alone (the link pass's): its sentence fits the template.
pub fn with_text<'d>(diagnostics: &'d Diagnostics, template_: &str) -> Vec<&'d Diagnostic> {
    diagnostics
        .iter()
        .filter(|d| match template(d) {
            Some(template) => template == template_,
            None => d.vanilla().is_some_and(|line| fits(template_, &line)),
        })
        .collect()
}

/// Whether `line` is `template` with each `{}` filled.
fn fits(template: &str, line: &str) -> bool {
    let mut pieces = template.split("{}");
    let first = pieces.next().unwrap_or_default();
    let Some(mut rest) = line.strip_prefix(first) else {
        return false;
    };
    let pieces: Vec<&str> = pieces.collect();
    for (index, piece) in pieces.iter().enumerate() {
        if index + 1 == pieces.len() {
            return rest.ends_with(piece);
        }
        let Some(at) = rest.find(piece) else {
            return false;
        };
        rest = &rest[at + piece.len()..];
    }
    rest.is_empty()
}

/// Exactly one finding with `template`, a kept error (the game's level-3
/// line after which the recipe loads); returns it.
pub fn one_kept<'d>(diagnostics: &'d Diagnostics, template_: &str) -> &'d Diagnostic {
    let finding = one(diagnostics, template_, Severity::Error);
    assert!(finding.kept, "{finding:#?}");
    finding
}

/// Exactly one finding with `template`, at `severity`; returns it.
pub fn one<'d>(
    diagnostics: &'d Diagnostics,
    template_: &str,
    severity: Severity,
) -> &'d Diagnostic {
    let found = with_text(diagnostics, template_);
    assert_eq!(
        found.len(),
        1,
        "expected one `{template_}`, found {}:\n{diagnostics:#?}",
        found.len()
    );
    assert_eq!(found[0].severity, severity, "{:#?}", found[0]);
    found[0]
}

/// Every file below fixture directory `dir`, as pack-relative paths.
pub fn files_below(dir: &str) -> Vec<(String, Vec<u8>)> {
    bedrock_addon_test_support::files_below(&fixtures().join(dir))
}
