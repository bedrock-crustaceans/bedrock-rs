//! What the POI tests share: the fixture files, loading one document and the group of one
//! pack's files. The stacks of several packs are in `bedrock_addon`'s `tests/it/poi/stacks.rs`.
//!
//! A fixture is `tests/fixtures/<name>/`: one behaviour-pack tree (`poi/…`) or, for a
//! stack, `stack/<n>_<pack>/poi/…` with `0_…` the highest priority. Unless a test says
//! otherwise the context is the crate's engine, 1.26.70, which reads POI documents with no
//! experiment.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::fmt::Write as _;
use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{
    Experiment, Experiments, LoadContext, LoadOptions, StackCx, WalkFile,
};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::{PackRef, PackSide, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_core::version::known;
use bedrock_addon_family_poi::{LOADER, Poi};
use uuid::Uuid;

/// The fixture directory `tests/fixtures/<name>`.
pub fn fixture_dir(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name)
}

/// A fixture file's text.
pub fn fixture(rest: &str) -> String {
    let path = fixture_dir(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The options of a world with the `poi` experiment on, which only a game below 1.26.70 reads
/// POI documents for.
pub fn poi_experiment_options() -> LoadOptions {
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::Poi);
    LoadOptions {
        experiments,
        ..LoadOptions::default()
    }
}

/// A behaviour-pack context loaded with `options`.
pub fn context_with(options: &LoadOptions, base_game: bool) -> LoadContext {
    LoadContext::for_pack(
        options,
        Uuid::from_u128(7),
        PackType::Behavior,
        Some(MinEngineVersion::new(1, 26, 40)),
        base_game,
    )
}

/// A behaviour-pack context of a game below 1.26.70, loaded with `options`: it reads POI
/// documents only under the `poi` experiment.
pub fn context_before_1_26_70(options: &LoadOptions) -> LoadContext {
    let mut cx = context_with(options, false);
    cx.engine_version = known::V1_26_60;
    cx
}

/// A behaviour-pack context at the engine version, 1.26.70, with no experiment.
pub fn context() -> LoadContext {
    context_with(&LoadOptions::default(), false)
}

/// Loads `text` as the document of type `T` at `poi/<file>` with `cx`.
pub fn load_with<T: Content>(text: &str, cx: &LoadContext) -> Result<Document<T>, Rejected> {
    T::parse(
        &PackPath::new("poi/document.json").expect("a pack path"),
        text.as_bytes(),
        cx,
    )
}

/// Loads `text` as the document of type `T` at the engine version.
pub fn load<T: Content>(text: &str) -> Result<Document<T>, Rejected> {
    load_with(text, &context())
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads<T: Content>(text: &str) -> Document<T> {
    match load::<T>(text) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {}", describe(rejected.diagnostics.iter())),
    }
}

/// Loads `text` and requires it to be rejected.
#[track_caller]
pub fn rejected<T: Content + std::fmt::Debug>(text: &str) -> Diagnostics {
    match load::<T>(text) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// Loads `text`, requires it to be rejected and returns the code names of its errors.
#[track_caller]
pub fn errors<T: Content + std::fmt::Debug>(text: &str) -> Vec<&'static str> {
    names(rejected::<T>(text).iter(), Severity::Error)
}

/// Whether `finding` is the closing error "Failed to load POI Type" every failed file ends
/// with. A test of one rule looks at the findings before it; `rules.rs` pins the
/// closing line itself.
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

/// A `minecraft:poi_block` document of `version` with `payload`.
pub fn block_document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": "{version}", "minecraft:poi_block": {payload}}}"#)
}

/// A `minecraft:poi_block` document at 1.26.40 with `payload`.
pub fn block(payload: &str) -> String {
    block_document("1.26.40", payload)
}

/// A `minecraft:poi_tag` document at 1.26.40 with `payload`.
pub fn tag(payload: &str) -> String {
    format!(r#"{{"format_version": "1.26.40", "minecraft:poi_tag": {payload}}}"#)
}

/// A minimal type document `identifier` of `blocks` (a JSON array) with `rest` (further
/// members, each ending in a comma) before `blocks`.
pub fn block_of(identifier: &str, rest: &str, blocks: &str) -> String {
    block(&format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, {rest} "blocks": {blocks}}}"#
    ))
}

/// A tag document `identifier` with `rest` (further members, each starting with a comma).
pub fn tag_of(identifier: &str, rest: &str) -> String {
    tag(&format!(
        r#"{{"description": {{"identifier": "{identifier}"}}{rest}}}"#
    ))
}

/// The group of the POI files of one behaviour pack at the top of a stack, loaded with
/// `options`: the files the loader's walk reads, in its order, through the loader's own parse
/// and combine. `base_game` loads the pack as one the game ships.
pub fn group_with(files: &[(&str, &str)], options: &LoadOptions, base_game: bool) -> Poi {
    group_in(files, options, &context_with(options, base_game))
}

/// [`group_with`] loading every file with `cx`, which `options` must have made.
pub fn group_in(files: &[(&str, &str)], options: &LoadOptions, cx: &LoadContext) -> Poi {
    group_of_packs(&[files], options, cx)
}

/// The group of the POI files of several behaviour packs, top pack first (stack index 0), each
/// pack's files walked as [`group_with`] walks them and the packs from the lowest up, as the
/// loader's walk does.
pub fn group_of_packs(packs: &[&[(&str, &str)]], options: &LoadOptions, cx: &LoadContext) -> Poi {
    let mut parsed = Vec::new();
    for (index, files) in packs.iter().enumerate().rev() {
        let mut walked: Vec<(usize, PackPath, &str)> = files
            .iter()
            .filter_map(|(path, text)| {
                let path = PackPath::new(path).expect("a pack path");
                LOADER
                    .walk
                    .matches(&path)
                    .map(|directory| (directory, path, *text))
            })
            .collect();
        walked.sort_by(|a, b| (a.0, a.1.as_str()).cmp(&(b.0, b.1.as_str())));
        let pack = PackRef::new(
            index,
            bedrock_addon_core::pack_identity::PackIdVersion::new(
                Uuid::from_u128(7 + index as u128),
                bedrock_addon_core::version::SemVersion::new(1, 0, 0),
                PackType::Behavior,
            ),
            "pack",
        );
        parsed.extend(walked.into_iter().map(|(_, path, text)| {
            let file = WalkFile {
                pack: pack.clone(),
                side: PackSide::Behavior,
                path: path.clone(),
                key: path,
                bytes: text.as_bytes().to_vec().into(),
            };
            (LOADER.parse)(&file, cx)
        }));
    }
    (LOADER.combine)(parsed, &StackCx::new(options, &[]))
}

/// The group of one pack of `files` (`(path, text)`) at the engine version.
pub fn group(files: &[(&str, &str)]) -> Poi {
    group_with(files, &LoadOptions::default(), false)
}

/// The files below the fixture directory `name`, as `(path in the pack, text)`.
fn fixture_files(name: &str) -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, base: &std::path::Path, out: &mut Vec<(String, String)>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let relative = path.strip_prefix(base).unwrap().to_string_lossy();
                out.push((
                    relative.replace('\\', "/"),
                    std::fs::read_to_string(&path).unwrap(),
                ));
            }
        }
    }
    let dir = fixture_dir(name);
    let mut out = Vec::new();
    walk(&dir, &dir, &mut out);
    out
}

/// The group of the fixture `name`, one pack tree, with `options`; `base_game` as in
/// [`group_with`].
pub fn fixture_group_with(name: &str, options: &LoadOptions, base_game: bool) -> Poi {
    fixture_group_in(name, options, &context_with(options, base_game))
}

/// The group of the fixture `name`, one pack tree, loaded with `cx` as [`group_in`].
pub fn fixture_group_in(name: &str, options: &LoadOptions, cx: &LoadContext) -> Poi {
    let files = fixture_files(name);
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    group_in(&borrowed, options, cx)
}

/// The group of the fixture `name`, a user pack at the engine version.
pub fn fixture_group(name: &str) -> Poi {
    fixture_group_with(name, &LoadOptions::default(), false)
}

/// The errors of `findings` as `(code, JSON path)`, the closing line left out.
pub fn errors_at(findings: &Diagnostics) -> Vec<(&'static str, String)> {
    findings
        .iter()
        .filter(|d| d.severity == Severity::Error && !is_closing(d))
        .map(|d| (d.code.id(), d.location.json_path.to_string()))
        .collect()
}

/// A minimal type payload.
pub const FORGE: &str =
    r#"{"description": {"identifier": "test:forge"}, "blocks": ["minecraft:anvil"]}"#;

/// A type document with `member` (`"key": value`) beside the required members.
pub fn forge_with(member: &str) -> String {
    block_of(
        "test:forge",
        &format!("{member},"),
        r#"["minecraft:anvil"]"#,
    )
}

/// The findings of the group named `code`.
pub fn found<'a>(poi: &'a Poi, code: &str) -> Vec<&'a Diagnostic> {
    poi.diagnostics().filter(|d| d.code.id() == code).collect()
}

/// The file of a finding.
pub fn file(finding: &Diagnostic) -> Option<&str> {
    finding.location.path.as_ref().map(PackPath::as_str)
}

/// Requires the group to have no finding at all.
#[track_caller]
pub fn clean(poi: &Poi) {
    assert_eq!(
        poi.diagnostics().count(),
        0,
        "{}",
        describe(poi.diagnostics())
    );
}
