//! What the material stack tests share: the family's fixture files, the documents built from
//! members, the shape a test compares of a finding and a small deterministic generator. The in-line
//! resource stacks are `tests/it/material/stacks.rs`.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_family_material::{MaterialGroup, Materials};

/// The bytes of the fixture file `name` of the material family's crate
/// (`families/material/tests/fixtures/<name>`).
pub fn fixture(name: &str) -> Vec<u8> {
    let path = bedrock_addon_test_support::fixture::of("families/material").join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The fixture file `name` as text.
pub fn fixture_text(name: &str) -> String {
    String::from_utf8(fixture(name)).expect("a UTF-8 fixture")
}

/// A wrapped `1.0.0` file whose materials are `members` (the text between the braces).
pub fn wrapped(members: &str) -> String {
    format!(r#"{{"materials": {{"version": "1.0.0", {members}}}}}"#)
}

/// A flat file whose materials are `members`.
pub fn flat(members: &str) -> String {
    format!("{{{members}}}")
}

/// The bytes a finding's span covers in `text`.
pub fn text_of<'a>(finding: &Diagnostic, text: &'a str) -> Option<&'a str> {
    let span = finding.location.span?;
    let start = span.offset as usize;
    Some(&text[start..start + span.len as usize])
}

/// The value `finding`'s path names in `text`, when the text has one there.
pub fn named(finding: &Diagnostic, text: &str) -> Option<bedrock_addon_json::Value> {
    use bedrock_addon_json::JsonPathSegment;
    let text = text.trim_start_matches('\u{feff}');
    let mut value = bedrock_addon_json::from_str_jsonc(text).ok()?;
    for segment in finding.location.json_path.segments() {
        value = match segment {
            JsonPathSegment::Key(key) => value.as_object()?.get(key)?.clone(),
            JsonPathSegment::Index(index) => value.as_array()?.get(index)?.clone(),
        };
    }
    Some(value)
}

/// What a test compares of a finding: the code's name, the severity, the place in the document
/// and the rendered text.
pub type Rendered = (&'static str, Severity, String, String);

/// Every finding of `diagnostics`, in order.
pub fn rendered<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Rendered> {
    diagnostics
        .into_iter()
        .map(|finding| {
            (
                finding.code.id(),
                finding.severity,
                finding.location.json_path.to_string(),
                finding.code.to_string(),
            )
        })
        .collect()
}

/// One expected finding.
pub fn finding(code: &'static str, severity: Severity, at: &str, text: &str) -> Rendered {
    (code, severity, at.to_owned(), text.to_owned())
}

/// The findings of the whole group.
pub fn all(materials: &Materials) -> Vec<Rendered> {
    rendered(materials.diagnostics())
}

/// The names of `group`, sorted.
pub fn names(group: &MaterialGroup) -> Vec<String> {
    let mut names: Vec<String> = group.names().collect();
    names.sort();
    names
}

/// The name of the pack a finding names (`pack 1` is the lowest pack of [`stack`]).
pub fn pack_name(finding: &Diagnostic) -> Option<String> {
    finding
        .location
        .pack
        .as_ref()
        .map(|pack| pack.name().to_owned())
}

/// A small deterministic generator (xorshift64*).
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "the remainder is below `n`, which is a usize"
    )]
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn chance(&mut self, one_in: usize) -> bool {
        self.below(one_in) == 0
    }
}
