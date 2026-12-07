//! The documents and contexts the tests of the shifts family share.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_shifts::ShiftsFile;
use uuid::Uuid;

pub const PATH: &str = "shifts.json";

/// The document of the game's `ShiftsInputMinSupportedVersion_TryBinaryTransform_ExpectSuccess`
/// test: one collection of four steps.
pub const SEASONS: &str = r#"{"format_version": "1.26.20", "minecraft:shifts": {"collections": [{"collection": "test:seasons", "steps": ["summer", "fall", "winter", "spring"]}]}}"#;

/// A 1.26.20 document around `collections` (the array's elements).
pub fn file(collections: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:shifts": {{"collections": [{collections}]}}}}"#
    )
}

/// One entry, as the game's loader tests write it.
pub fn entry(collection: &str, steps: &[&str]) -> String {
    let steps: Vec<String> = steps.iter().map(|step| format!("\"{step}\"")).collect();
    format!(
        r#"{{ "collection": "{collection}", "steps": [{}] }}"#,
        steps.join(", ")
    )
}

/// A behaviour pack's context, a base-game pack's or a user pack's.
pub fn context(base_game: bool) -> LoadContext {
    LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 70)),
        base_game,
    )
}

pub fn parse_with(text: &str, cx: &LoadContext) -> Result<Document<ShiftsFile>, Rejected> {
    ShiftsFile::parse(&PackPath::new(PATH).unwrap(), text.as_bytes(), cx)
}

/// Loads `text` as a user pack's file.
pub fn parse(text: &str) -> Result<Document<ShiftsFile>, Rejected> {
    parse_with(text, &context(false))
}

#[track_caller]
pub fn loads(text: &str) -> Document<ShiftsFile> {
    parse(text).unwrap_or_else(|rejected| panic!("{:#?}", lines(&rejected.diagnostics)))
}

#[track_caller]
pub fn rejected(text: &str) -> Diagnostics {
    match parse(text) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

pub fn lines(diagnostics: &Diagnostics) -> Vec<String> {
    diagnostics
        .iter()
        .map(|d| format!("{} {:?} | {d}", d.code.id(), d.severity))
        .collect()
}

/// Requires `diagnostics` to hold exactly one error, named `code`.
#[track_caller]
pub fn one_error<'a>(diagnostics: &'a Diagnostics, code: &str) -> &'a Diagnostic {
    let errors: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 1, "{:#?}", lines(diagnostics));
    assert_eq!(errors[0].code.id(), code, "{:#?}", lines(diagnostics));
    errors[0]
}
