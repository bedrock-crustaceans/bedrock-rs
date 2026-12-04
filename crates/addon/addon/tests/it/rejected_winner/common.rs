//! The stacks of the tests and what a test reads of them. A stack is given top first, one file
//! per pack; its packs are named by their place, `top`, `middle` and `low`.

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::document::{Definition, Document, Registry, Rejected};
use bedrock_addon::id::Id;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{
    Behavior, OpenOptions, Pack, PackOrigin, PackRef, PackStack, Resource, Side,
};
use bedrock_addon::storage::PackPath;
use uuid::Uuid;

// ---- packs and stacks -----------------------------------------------------------------------

/// The name of the pack at `position` (0 = top) of a stack of `count` packs.
fn name(position: usize, count: usize) -> &'static str {
    match position {
        0 => "top",
        p if p + 1 == count => "low",
        _ => "middle",
    }
}

/// The stack of `packs`, top first, each `(origin, path, text)`: a pack of `module` type
/// (`data`, `resources`) whose manifest says `engine`, holding `text` at `path`.
fn stack<S: Side>(
    module: &str,
    engine: &str,
    options: LoadOptions,
    packs: &[(PackOrigin, &str, &str)],
) -> PackStack<S> {
    let packs: Vec<Pack> = packs
        .iter()
        .enumerate()
        .map(|(position, (origin, path, text))| {
            let n = position as u128 + 1;
            let manifest = format!(
                r#"{{"format_version": 2, "header": {{"name": "{}", "description": "", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": {engine}}}, "modules": [{{"type": "{module}", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
                name(position, packs.len()),
                Uuid::from_u128(n),
                Uuid::from_u128(n + 1000),
            );
            let files = vec![
                (
                    PackPath::new("manifest.json").expect("a pack path"),
                    manifest.into_bytes(),
                ),
                (
                    PackPath::new(path).expect("a pack path"),
                    text.as_bytes().to_vec(),
                ),
            ];
            let options = OpenOptions {
                origin: *origin,
                ..OpenOptions::default()
            };
            Pack::from_files(files, &options).expect("the pack opens")
        })
        .collect();
    PackStack::<S>::of(packs, options).expect("a stack")
}

/// A behaviour stack (engine 1.26.20) of user packs, each holding one `(path, text)`.
pub fn behavior(files: &[(&str, &str)]) -> PackStack<Behavior> {
    let packs: Vec<(PackOrigin, &str, &str)> = files
        .iter()
        .map(|(path, text)| (PackOrigin::User, *path, *text))
        .collect();
    behavior_with(&packs, LoadOptions::default())
}

/// A behaviour stack (engine 1.26.20) of `packs`, each `(origin, path, text)`, loaded with
/// `options`.
pub fn behavior_with(
    packs: &[(PackOrigin, &str, &str)],
    options: LoadOptions,
) -> PackStack<Behavior> {
    stack("data", "[1, 26, 20]", options, packs)
}

/// A behaviour stack (engine 1.26.20) of user packs, each holding its text at `path`.
pub fn behavior_copies(path: &str, texts: &[&str]) -> PackStack<Behavior> {
    behavior_copies_with(path, texts, LoadOptions::default())
}

/// [`behavior_copies`] loaded with `options`.
pub fn behavior_copies_with(
    path: &str,
    texts: &[&str],
    options: LoadOptions,
) -> PackStack<Behavior> {
    let packs: Vec<(PackOrigin, &str, &str)> = texts
        .iter()
        .map(|text| (PackOrigin::User, path, *text))
        .collect();
    behavior_with(&packs, options)
}

/// A behaviour stack (engine 1.26.40) with the Beta APIs on, of user packs each holding its
/// text at `path`.
pub fn beta_behavior_copies(path: &str, texts: &[&str]) -> PackStack<Behavior> {
    let packs: Vec<(PackOrigin, &str, &str)> = texts
        .iter()
        .map(|text| (PackOrigin::User, path, *text))
        .collect();
    let options = LoadOptions {
        beta_apis: true,
        ..LoadOptions::default()
    };
    stack("data", "[1, 26, 40]", options, &packs)
}

/// A resource stack (engine 1.21.100) of user packs, each holding its text at `path`.
pub fn resource_copies(path: &str, texts: &[&str]) -> PackStack<Resource> {
    let packs: Vec<(PackOrigin, &str, &str)> = texts
        .iter()
        .map(|text| (PackOrigin::User, path, *text))
        .collect();
    stack("resources", "[1, 21, 100]", LoadOptions::default(), &packs)
}

// ---- what a test reads ----------------------------------------------------------------------

/// Where a definition comes from: its pack's position in the stack (0 = top) and its file.
pub type Source = (Option<usize>, String);

/// The source of the effective definition, `None` when there is none.
pub fn source<T>(document: Option<&Document<T>>) -> Option<Source> {
    document.map(|d| (d.origin().pack.index(), d.origin().path.as_str().to_owned()))
}

/// The effective definition is the one of the pack at `position`, in `path`.
pub fn from_pack(position: usize, path: &str) -> Source {
    (Some(position), path.to_owned())
}

/// The sources of the rejected files.
pub fn refused<'a>(rejected: impl IntoIterator<Item = &'a Rejected>) -> Vec<Source> {
    rejected
        .into_iter()
        .map(|r| (r.origin.pack.index(), r.origin.path.as_str().to_owned()))
        .collect()
}

/// The name of the pack whose definition of `id` is effective.
pub fn effective<'r, T: Definition>(
    registry: &'r Registry<T>,
    id: &Id<T::Kind>,
) -> Option<&'r str> {
    registry.get(id).map(|d| d.origin().pack.name())
}

/// The names of the packs whose documents were rejected.
pub fn rejected_packs(rejected: &[Rejected]) -> Vec<&str> {
    rejected.iter().map(|r| r.origin.pack.name()).collect()
}

/// The code names of the error findings at the file `path` of the pack named `pack`.
pub fn errors_at<'a>(
    findings: impl Iterator<Item = &'a Diagnostic>,
    pack: &str,
    path: &str,
) -> Vec<&'static str> {
    findings
        .filter(|f| f.severity == Severity::Error)
        .filter(|f| f.location.pack.as_ref().is_some_and(|p| p.name() == pack))
        .filter(|f| f.location.path.as_ref().is_some_and(|p| p.as_str() == path))
        .map(|f| f.code.id())
        .collect()
}

/// A finding as `severity code pack path | text`, for failure messages.
fn line(finding: &Diagnostic) -> String {
    format!(
        "{:?} {} pack {:?} {:?} | {}",
        finding.severity,
        finding.code.id(),
        finding.location.pack.as_ref().and_then(PackRef::index),
        finding.location.path.as_ref().map(PackPath::as_str),
        finding.code
    )
}

/// Requires a finding named `code` at `severity`, located in the pack at `pack` (0 = top) and
/// at the file `path`.
#[track_caller]
pub fn reported<'a>(
    findings: impl Iterator<Item = &'a Diagnostic>,
    code: &str,
    severity: Severity,
    pack: usize,
    path: &str,
) {
    let all: Vec<&Diagnostic> = findings.collect();
    let hit = all.iter().any(|f| {
        f.code.id() == code
            && f.severity == severity
            && f.location.pack.as_ref().and_then(PackRef::index) == Some(pack)
            && f.location.path.as_ref().map(PackPath::as_str) == Some(path)
    });
    assert!(
        hit,
        "no {severity:?} {code} in pack {pack} at {path}: {:#?}",
        all.iter().map(|f| line(f)).collect::<Vec<_>>()
    );
}
