//! What the POI stack tests share: the fixture files, the load options and the documents
//! built from members. The packs and stacks built from them are in `stacks.rs`.
//!
//! A fixture of the family is `tests/fixtures/<name>/` of `bedrock_addon_family_poi`: one
//! behaviour-pack tree (`poi/…`) or, for a stack, `stack/<n>_<pack>/poi/…` with `0_…` the
//! highest priority. Unless a test says otherwise the `poi` experiment is on.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::fmt::Write as _;
use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::load::{Experiment, Experiments, LoadOptions};
use bedrock_addon_core::pack_identity::PackPath;

/// The fixture directory `<name>` of the POI family's `tests/fixtures`.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/poi").join(name)
}

/// A file of the family's pack fragment of the determinism stack, which the poi family's
/// fixtures hold (`tests/fixtures/determinism`).
pub fn determinism_fixture(rest: &str) -> String {
    let path = fixture_dir("determinism").join(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The world options with the `poi` experiment on.
pub fn poi_options() -> LoadOptions {
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::Poi);
    LoadOptions {
        experiments,
        ..LoadOptions::default()
    }
}

/// Whether `finding` is the closing error "Failed to load POI Type" every failed file ends
/// with.
pub fn is_closing(finding: &Diagnostic) -> bool {
    finding.is(&bedrock_addon_family_poi::codes::FAILED_TO_LOAD)
}

/// The code names of the findings at `severity`, the closing line left out.
pub fn names<'a>(
    findings: impl IntoIterator<Item = &'a Diagnostic>,
    severity: Severity,
) -> Vec<&'static str> {
    findings
        .into_iter()
        .filter(|d| d.severity == severity && !is_closing(d))
        .map(|d| d.code.id())
        .collect()
}

/// The findings, one per line: severity, code, file, JSON path, text.
pub fn describe<'a>(findings: impl IntoIterator<Item = &'a Diagnostic>) -> String {
    findings.into_iter().fold(String::new(), |mut out, f| {
        write!(
            out,
            "\n  {} {} {:?} {} {}",
            f.severity,
            f.code.id(),
            f.location.path.as_ref().map(PackPath::as_str),
            f.location.json_path,
            f.code
        )
        .unwrap();
        out
    })
}

/// A minimal type document `identifier` of `blocks` (a JSON array) with `rest` (further
/// members, each ending in a comma) before `blocks`.
pub fn block_of(identifier: &str, rest: &str, blocks: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.40", "minecraft:poi_block": {{"description": {{"identifier": "{identifier}"}}, {rest} "blocks": {blocks}}}}}"#
    )
}

/// A tag document `identifier` with `rest` (further members, each starting with a comma).
pub fn tag_of(identifier: &str, rest: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.40", "minecraft:poi_tag": {{"description": {{"identifier": "{identifier}"}}{rest}}}}}"#
    )
}
