//! Helpers of the function tests. A fixture under `tests/fixtures/` is a directory with one
//! sub-directory per pack, `p0` (the highest priority), `p1`, …, each holding a
//! `manifest.json` with the pack's `min_engine_version` and a `functions/` tree. These tests
//! read one file of one pack at a time, through the family's own parse, with the context its
//! pack's manifest gives.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_function::{Function, FunctionLine, TickList};

/// The directory of fixture `name`.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name)
}

/// The bytes of `path` in pack `pack` of fixture `fixture`.
pub fn fixture_file(fixture: &str, pack: &str, path: &str) -> Vec<u8> {
    let file = fixture_dir(fixture).join(pack).join(path);
    std::fs::read(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

/// The context pack `pack` of fixture `fixture` loads its files with: the `min_engine_version`
/// of its manifest, none when the manifest has none.
pub fn pack_cx(fixture: &str, pack: &str) -> LoadContext {
    let text = String::from_utf8(fixture_file(fixture, pack, "manifest.json")).unwrap();
    let manifest = bedrock_addon_json::from_str(&text).expect("a manifest");
    let version = manifest
        .get_path(&["header", "min_engine_version"])
        .map(|version| {
            let parts: Vec<u16> = version
                .as_array()
                .expect("a version array")
                .iter()
                .map(|part| u16::try_from(part.as_u64().unwrap()).unwrap())
                .collect();
            let [major, minor, patch] = parts[..] else {
                panic!("three version parts, not {parts:?}");
            };
            MinEngineVersion::new(major, minor, patch)
        });
    let mut cx = LoadContext::detached();
    cx.min_engine_version = version;
    cx
}

/// Function `name` (`functions/<name>.mcfunction`) of pack `pack` of fixture `fixture`,
/// loaded or rejected.
pub fn load_function(
    fixture: &str,
    pack: &str,
    name: &str,
) -> Result<Document<Function>, Rejected> {
    let path = format!("functions/{name}.mcfunction");
    let bytes = fixture_file(fixture, pack, &path);
    let path = PackPath::new(&path).expect("a pack path");
    Function::parse(&path, &bytes, &pack_cx(fixture, pack))
}

/// Function `name` of pack `pack` of fixture `fixture`, which must load.
#[track_caller]
pub fn function(fixture: &str, pack: &str, name: &str) -> Document<Function> {
    load_function(fixture, pack, name)
        .unwrap_or_else(|rejected| panic!("{fixture}/{pack}/{name}: {rejected}"))
}

/// The rejection of function `name` of pack `pack` of fixture `fixture`, which must be
/// rejected.
#[track_caller]
pub fn rejected(fixture: &str, pack: &str, name: &str) -> Rejected {
    match load_function(fixture, pack, name) {
        Ok(document) => panic!("{fixture}/{pack}/{name} loaded: {:?}", document.value()),
        Err(rejected) => rejected,
    }
}

/// The tick list (`functions/tick.json`) of pack `pack` of fixture `fixture`, which must load.
#[track_caller]
pub fn tick_list(fixture: &str, pack: &str) -> Document<TickList> {
    let path = PackPath::from_static("functions/tick.json");
    let bytes = fixture_file(fixture, pack, path.as_str());
    TickList::parse(&path, &bytes, &pack_cx(fixture, pack))
        .unwrap_or_else(|rejected| panic!("{fixture}/{pack}: {rejected}"))
}

/// The trimmed command lines of `function`.
pub fn commands(function: &Function) -> Vec<&str> {
    function
        .commands
        .iter()
        .map(|line| line.raw.trim())
        .collect()
}

/// What a test compares of a finding: the code's name, the severity and the rendered text.
pub type Rendered = (&'static str, Severity, String);

/// Every finding of `diagnostics`, in order, as its code name, severity and text.
pub fn rendered<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Rendered> {
    diagnostics
        .into_iter()
        .map(|finding| {
            (
                finding.code.id(),
                finding.severity,
                finding.code.to_string(),
            )
        })
        .collect()
}

/// One expected finding.
pub fn finding(code: &'static str, severity: Severity, text: &str) -> Rendered {
    (code, severity, text.to_owned())
}

/// The command line `raw` at line `line`.
pub fn line(line: u32, raw: &str) -> FunctionLine {
    FunctionLine {
        line,
        raw: raw.to_owned(),
    }
}

/// Vanilla's header before a function's line errors.
pub fn header(name: &str) -> String {
    format!("Function {name} failed to load correctly with error(s):")
}

/// The unknown-command error with `text`.
pub fn unknown(severity: Severity, text: &str) -> Rendered {
    finding("function/unknown_command", severity, text)
}

/// The findings of function `name` of the one pack of fixture `fixture`, which rejects it,
/// header included.
pub fn rejected_findings(fixture: &str, name: &str) -> Vec<Rendered> {
    rendered(&rejected(fixture, "p0", name).diagnostics)
}

/// The function file `text` at `functions/<name>.mcfunction` of a pack loaded with `cx`, which
/// must load.
#[track_caller]
pub fn parse_with(name: &str, text: &[u8], cx: &LoadContext) -> Function {
    let path = PackPath::new(&format!("functions/{name}.mcfunction")).unwrap();
    Function::parse(&path, text, cx)
        .unwrap_or_else(|rejected| panic!("{rejected}"))
        .into_value()
}

/// The function file `text` at `functions/<name>.mcfunction` of a pack at the engine version.
#[track_caller]
pub fn parse(name: &str, text: &[u8]) -> Function {
    parse_with(name, text, &LoadContext::detached())
}

/// The tick list `text` of a pack at the engine version, which must load.
#[track_caller]
pub fn parse_tick(text: &str) -> TickList {
    let path = PackPath::from_static("functions/tick.json");
    TickList::parse(&path, text.as_bytes(), &LoadContext::detached())
        .unwrap_or_else(|rejected| panic!("{rejected}"))
        .into_value()
}
