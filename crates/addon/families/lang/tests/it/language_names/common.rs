//! Helpers of the `language_names.json` tests: the fixtures under
//! `tests/fixtures/language_names/`, the document read from bytes, and the shortcuts the tests
//! share.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_lang::Language;
use bedrock_addon_family_lang::languages::LanguageNames;

/// The bytes of fixture `name` (below `tests/fixtures/`).
pub fn fixture(name: &str) -> Vec<u8> {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The document `bytes` read as `texts/language_names.json`.
pub fn names_bytes(bytes: &[u8]) -> Result<Document<LanguageNames>, Rejected> {
    LanguageNames::parse(
        &PackPath::from_static("texts/language_names.json"),
        bytes,
        &LoadContext::detached(),
    )
}

/// `language_names/<name>.json`, which must load.
pub fn names(name: &str) -> Document<LanguageNames> {
    names_bytes(&fixture(&format!("language_names/{name}.json")))
        .unwrap_or_else(|rejected| panic!("{name}: {:#?}", rejected.diagnostics))
}

/// The `(code, name)` pairs of a document, in order.
pub fn pairs(names: &LanguageNames) -> Vec<(&str, &str)> {
    names
        .entries
        .iter()
        .map(|(code, name)| (code.as_str(), name.as_str()))
        .collect()
}

pub fn lang_of(code: &str) -> Language {
    Language::new(code)
}

/// The path a finding names inside the file.
pub fn at(diagnostic: &Diagnostic) -> String {
    diagnostic.location.json_path.to_string()
}

/// The one finding of `diagnostics`.
pub fn only(diagnostics: &Diagnostics) -> &Diagnostic {
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    diagnostics.iter().next().unwrap()
}
