//! `Family::close`, the post-parse hook every family may implement, a family with a beta
//! struct included, and the closed entry points that run it once per file.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Location, Phase, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ComponentTable, Family, finish_file, load, load_file, parse_as_written, parse_file_as_written,
};
use bedrock_addon_json::JsonSlice;

use crate::versioning::common::toy_at;
use crate::versioning::toy::{Toy120, ToyBeta, ToyComponent, v1_0_0, v1_1_0};

/// A family with a real beta struct that closes a failed load with a line of its own.
pub struct Closing;

pub mod closing {
    use super::*;
    bedrock_addon_core::version_chain! {
        family = Closing;
        /// The toy's chain for the closing family.
        pub enum History {
            V1_0_0(v1_0_0::Toy),
            V1_1_0(v1_1_0::Toy),
            V1_2_0(Toy120),
        }
        beta = Beta(ToyBeta);
    }
}

const CLOSING_LINE: &str = "Failed to load toy";

/// The closing line's code.
fn closing_code() -> Code {
    core_codes::DOCUMENT_REJECTED_WORDED.with([CLOSING_LINE])
}

impl Family for Closing {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
    type Latest = Toy120;
    type Beta = ToyBeta;
    type Component = ToyComponent;
    type History = closing::History;
    fn components() -> &'static ComponentTable<Self> {
        &ComponentTable::EMPTY
    }

    fn close(diagnostics: &mut Diagnostics, _: Option<JsonSlice<'_>>, _: &PackPath, failed: bool) {
        if failed {
            diagnostics.push(Diagnostic::new(
                core_codes::DOCUMENT_REJECTED_WORDED.with([CLOSING_LINE]),
                Severity::Error,
                Phase::Parse,
                Location::default(),
            ));
        }
    }
}

fn closed<F: Family>(failed: bool) -> Diagnostics {
    let mut diagnostics = Diagnostics::default();
    F::close(
        &mut diagnostics,
        None,
        &PackPath::from_static("toys/a.json"),
        failed,
    );
    diagnostics
}

#[test]
fn a_family_with_a_beta_struct_closes_a_failed_load() {
    let failed = closed::<Closing>(true);
    assert_eq!(failed.len(), 1, "the failed load gets the closing line");
    assert_eq!(failed.iter().next().map(|d| &d.code), Some(&closing_code()));
}

#[test]
fn a_family_with_a_beta_struct_leaves_a_loaded_file_alone() {
    assert_eq!(
        closed::<Closing>(false).len(),
        0,
        "a loaded file is left alone"
    );
}

#[test]
fn close_is_a_no_op_by_default() {
    assert_eq!(closed::<crate::versioning::toy::Toy>(true).len(), 0);
}

fn closing_lines(diagnostics: &Diagnostics) -> usize {
    diagnostics
        .iter()
        .filter(|d| d.code == closing_code())
        .count()
}

fn path() -> PackPath {
    PackPath::from_static("toys/a.json")
}

/// A file's load closes once, at its end: the closing line for a failed file.
#[test]
fn load_file_closes_a_failed_file_once() {
    let failed = load_file::<Closing>(
        JsonSlice::new(&toy_at(r#""0.9.0""#)),
        &path(),
        &LoadContext::detached(),
    );
    assert!(failed.value.is_none());
    assert_eq!(
        closing_lines(&failed.diagnostics),
        1,
        "{:?}",
        failed.diagnostics
    );
}

/// A file that loads gets no closing line.
#[test]
fn a_loaded_file_s_load_adds_no_closing_line() {
    let loaded = load_file::<Closing>(
        JsonSlice::new(&toy_at(r#""1.2.0""#)),
        &path(),
        &LoadContext::detached(),
    );
    assert!(loaded.value.is_some(), "{:?}", loaded.diagnostics);
    assert_eq!(closing_lines(&loaded.diagnostics), 0);
}

/// The unclosed stages do not close.
#[test]
fn the_unclosed_load_does_not_close() {
    let unclosed = load::<Closing>(
        JsonSlice::new(&toy_at(r#""0.9.0""#)),
        &LoadContext::detached(),
    );
    assert_eq!(closing_lines(&unclosed.diagnostics), 0);
}

/// A parse that fails ends the file: its stage closes it.
#[test]
fn parse_file_as_written_closes_a_file_its_parse_ends() {
    let text = toy_at(r#""0.9.0""#);
    let parsed =
        parse_file_as_written::<Closing>(JsonSlice::new(&text), &path(), &LoadContext::detached());
    assert_eq!(
        closing_lines(&parsed.diagnostics),
        1,
        "{:?}",
        parsed.diagnostics
    );
}

/// The unclosed parse stage does not close, and the rest of a load closes what it is given once.
#[test]
fn the_rest_of_a_load_closes_a_failed_parse_once() {
    let cx = LoadContext::detached();
    let text = toy_at(r#""0.9.0""#);
    let document = JsonSlice::new(&text);
    let unclosed = parse_as_written::<Closing>(document, &cx);
    assert_eq!(closing_lines(&unclosed.diagnostics), 0);
    let finished = finish_file::<Closing>(unclosed, Some(document), &path(), &cx);
    assert_eq!(
        closing_lines(&finished.diagnostics),
        1,
        "{:?}",
        finished.diagnostics
    );
}

/// A family whose close pushes a line on every file, loaded or not.
pub struct Always;

pub mod always {
    use super::*;
    bedrock_addon_core::version_chain! {
        family = Always;
        /// The toy's chain for the always-closing family.
        pub enum History {
            V1_0_0(v1_0_0::Toy),
            V1_1_0(v1_1_0::Toy),
            V1_2_0(Toy120),
        }
        beta = Beta(ToyBeta);
    }
}

impl Family for Always {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
    type Latest = Toy120;
    type Beta = ToyBeta;
    type Component = ToyComponent;
    type History = always::History;
    fn components() -> &'static ComponentTable<Self> {
        &ComponentTable::EMPTY
    }

    fn close(diagnostics: &mut Diagnostics, _: Option<JsonSlice<'_>>, _: &PackPath, _: bool) {
        diagnostics.push(Diagnostic::new(
            core_codes::DOCUMENT_REJECTED_WORDED.with([CLOSING_LINE]),
            Severity::Info,
            Phase::Parse,
            Location::default(),
        ));
    }
}

/// A file loaded in two stages, the parse stage then the rest, is closed once: by the rest when
/// the parse gave a value.
#[test]
fn a_file_loaded_in_two_stages_closes_once() {
    let cx = LoadContext::detached();
    let loaded = toy_at(r#""1.2.0""#);
    let document = JsonSlice::new(&loaded);
    let parsed = parse_file_as_written::<Always>(document, &path(), &cx);
    assert!(parsed.value.is_some(), "{:?}", parsed.diagnostics);
    assert_eq!(closing_lines(&parsed.diagnostics), 0, "the rest closes");
    let finished = finish_file::<Always>(parsed, Some(document), &path(), &cx);
    assert_eq!(
        closing_lines(&finished.diagnostics),
        1,
        "{:?}",
        finished.diagnostics
    );
}

/// A file loaded in one call is closed once, as in two stages.
#[test]
fn a_file_loaded_in_one_call_closes_once() {
    let loaded = toy_at(r#""1.2.0""#);
    let whole = load_file::<Always>(JsonSlice::new(&loaded), &path(), &LoadContext::detached());
    assert_eq!(closing_lines(&whole.diagnostics), 1);
}

/// A parse that gives no value ends the file: its stage closes, once.
#[test]
fn a_parse_that_gives_no_value_closes_the_file_once() {
    let refused = toy_at(r#""0.9.0""#);
    let parsed = parse_file_as_written::<Always>(
        JsonSlice::new(&refused),
        &path(),
        &LoadContext::detached(),
    );
    assert!(parsed.value.is_none());
    assert_eq!(closing_lines(&parsed.diagnostics), 1);
}
