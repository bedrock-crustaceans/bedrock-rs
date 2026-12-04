//! The audio files a sound definition names, judged by the link pass (`UnresolvedReference` for
//! a name that resolves to no file, `InvalidValue` for a name that ends in an extension), over
//! the client sound definitions and the sound files of the stack. Every finding here is this
//! crate's own: the game checks nothing at load.

use std::sync::Arc;

use bedrock_addon::diagnostic::{
    Diagnostic, DiagnosticDetail, Diagnostics, Kind, Phase, ReferenceHint, Severity,
};
use bedrock_addon::families::sound_file::SOUND_FILE_KIND;
use bedrock_addon::load::{BuiltIns, LoadOptions};
use bedrock_addon::pack::{Pack, PackOrigin, StackSet};

use crate::link::common::{resource_pack_of, stacks_from, stacks_of};

const DEFINITIONS: &str = "sounds/sound_definitions.json";

/// A 1.20.20 document whose definition `a` plays `names`.
fn plays(names: &[&str]) -> String {
    let names: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
    format!(
        r#"{{"format_version": "1.20.20", "sound_definitions": {{"a": {{"sounds": [{}]}}}}}}"#,
        names.join(", ")
    )
}

/// The head of an Ogg Vorbis file: the first page of a stream whose first packet is the
/// Vorbis identification header.
fn vorbis() -> Vec<u8> {
    let mut head = b"OggS".to_vec();
    head.resize(28, 0);
    head.extend(b"\x01vorbis");
    head.resize(64, 0);
    head
}

/// The resource pack `n` with `files`, each `(path, bytes)`.
fn pack(n: u128, files: &[(&'static str, Vec<u8>)]) -> Pack {
    let files: Vec<(&'static str, &'static [u8])> = files
        .iter()
        .map(|(path, bytes)| {
            let bytes: &'static [u8] = Box::leak(bytes.clone().into_boxed_slice());
            (*path, bytes)
        })
        .collect();
    resource_pack_of(n, &files)
}

/// The stacks of a world of the resource packs `packs`, top first, each with its origin:
/// `PackOrigin::Package` makes a pack the client's own.
fn stack_set(packs: Vec<(Pack, PackOrigin)>, options: LoadOptions) -> StackSet {
    stacks_from(Vec::new(), packs, options)
}

/// The link findings of a world of the served resource packs `packs`, top first.
fn linked_user(packs: Vec<Pack>) -> Diagnostics {
    stacks_of(Vec::new(), packs, LoadOptions::default()).link()
}

/// Built-ins that know the listed sound files.
struct VanillaIndex(&'static [&'static str]);

impl BuiltIns for VanillaIndex {
    fn contains(&self, kind: &'static str, id: &str) -> bool {
        kind == SOUND_FILE_KIND && self.0.contains(&id)
    }
}

/// The stacks of `packs` (top first, all served ones) over a client whose files are `index`.
fn with_index(packs: Vec<Pack>, index: &'static [&'static str]) -> StackSet {
    stack_set(
        packs
            .into_iter()
            .map(|pack| (pack, PackOrigin::User))
            .collect(),
        LoadOptions {
            built_ins: Some(Arc::new(VanillaIndex(index))),
            ..LoadOptions::default()
        },
    )
}

/// The findings of the sound definitions of `set` and of its link pass.
fn judged<'a>(set: &'a StackSet, link: &'a Diagnostics) -> Vec<&'a Diagnostic> {
    set.resource
        .sound_definitions_client()
        .diagnostics()
        .chain(link.iter())
        .collect()
}

/// The findings of `findings` whose code is called `code`.
fn of_code<'a>(
    findings: impl IntoIterator<Item = &'a Diagnostic>,
    code: &str,
) -> Vec<&'a Diagnostic> {
    findings
        .into_iter()
        .filter(|finding| finding.code.id() == code)
        .collect()
}

/// The names of the unresolved sound files, with the case hint of each.
fn unresolved<'a>(
    findings: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(String, Option<String>)> {
    of_code(findings, "core/unresolved_reference")
        .iter()
        .map(|d| match d.detail.as_deref() {
            Some(DiagnosticDetail::Reference { kind, id, hint }) => {
                assert_eq!(*kind, SOUND_FILE_KIND);
                assert_eq!(d.severity, Severity::Info);
                assert_eq!(d.phase, Phase::Link);
                let hint = hint.as_ref().map(|hint| match hint {
                    ReferenceHint::CaseMismatch(path) => path.clone(),
                    other => panic!("{other:?}"),
                });
                (id.clone(), hint)
            }
            other => panic!("{other:?}"),
        })
        .collect()
}

/// Requires no unresolved reference in `link`.
#[track_caller]
fn expect_no_unresolved(link: &Diagnostics) {
    assert!(
        link.iter().all(|d| d.kind() != Kind::UnresolvedReference),
        "no unresolved reference in {link:#?}"
    );
}

/// Requires no finding at all in `link`.
#[track_caller]
fn expect_clean(link: &Diagnostics) {
    assert!(link.iter().next().is_none(), "{link:#?}");
}

/// The pack index (0 = top) a finding is located in.
fn pack_of(finding: &Diagnostic) -> Option<usize> {
    finding
        .location
        .pack
        .as_ref()
        .and_then(bedrock_addon::pack::PackRef::index)
}

const PLAYS_X: &str =
    r#"{"format_version": "1.20.20", "sound_definitions": {"a": {"sounds": ["sounds/x"]}}}"#;

/// Built-ins that know `sounds/x.fsb`.
struct Client;

impl BuiltIns for Client {
    fn contains(&self, kind: &'static str, id: &str) -> bool {
        kind == SOUND_FILE_KIND && id == "sounds/x.fsb"
    }
}

/// A pack of one `sounds/sound_definitions.json` whose definition `a` plays `sounds/nope` and an
/// empty name.
fn only_definitions() -> Vec<Pack> {
    vec![pack(
        10,
        &[(DEFINITIONS, plays(&["sounds/nope", ""]).into_bytes())],
    )]
}

/// The game checks no name at load: the sound silently does not play. This crate says so, with
/// the client's files in view.
#[test]
fn a_name_without_a_file_is_unresolved_at_its_entry() {
    let set = with_index(only_definitions(), &[]);
    let link = set.link();
    assert_eq!(unresolved(link.iter()), [("sounds/nope".to_owned(), None)]);
    let finding = of_code(link.iter(), "core/unresolved_reference")[0];
    assert_eq!(
        finding.location.json_path.to_string(),
        "sound_definitions/a/sounds/0"
    );
    assert_eq!(pack_of(finding), Some(0));
}

/// An add-on's listing is partial by nature: without the client's own files in view (no
/// built-ins, no base-game pack that lists audio) nothing is said.
#[test]
fn a_name_without_a_file_is_not_judged_without_the_clients_files_in_view() {
    expect_no_unresolved(&linked_user(only_definitions()));
    let mut with_audio = only_definitions();
    with_audio.push(pack(20, &[("sounds/other.ogg", vorbis())]));
    expect_no_unresolved(&linked_user(with_audio));
}

#[test]
fn the_clients_file_index_resolves_a_name_whatever_the_format() {
    let set = with_index(
        vec![pack(
            10,
            &[(
                DEFINITIONS,
                plays(&["sounds/random/click", "sounds/w"]).into_bytes(),
            )],
        )],
        &["sounds/random/click.fsb", "sounds/w.wav"],
    );
    let link = set.link();
    let findings = judged(&set, &link);
    assert_eq!(findings.len(), 0, "{findings:#?}");
    assert!(
        set.resource
            .sound_files()
            .get("sounds/random/click")
            .is_none()
    );
}

#[test]
fn a_case_mismatch_does_not_resolve_and_names_the_file_it_matches() {
    let set = with_index(
        vec![pack(
            10,
            &[
                (DEFINITIONS, plays(&["sounds/boom"]).into_bytes()),
                ("sounds/Boom.ogg", vorbis()),
            ],
        )],
        &[],
    );
    assert_eq!(
        unresolved(set.link().iter()),
        [("sounds/boom".to_owned(), Some("sounds/Boom.ogg".to_owned()))]
    );
    let files = set.resource.sound_files();
    assert!(files.get("sounds/boom").is_none());
    assert!(files.get("sounds/Boom").is_some());
}

fn named_with_extensions() -> StackSet {
    with_index(
        vec![pack(
            10,
            &[
                (
                    DEFINITIONS,
                    plays(&["sounds/x.ogg", "sounds/y.MP3", "sounds/z.oggx"]).into_bytes(),
                ),
                ("sounds/x.ogg", vorbis()),
            ],
        )],
        &[],
    )
}

#[test]
fn a_name_that_ends_in_an_audio_extension_is_noted() {
    let link = named_with_extensions().link();
    let warned: Vec<String> = of_code(link.iter(), "core/invalid_value")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        warned,
        [
            "sound_definitions/a/sounds/0",
            "sound_definitions/a/sounds/1"
        ]
    );
    assert!(
        of_code(link.iter(), "core/invalid_value")
            .iter()
            .all(|d| d.severity == Severity::Info && d.phase == Phase::Link)
    );
}

/// The doubled path does not exist either.
#[test]
fn a_name_that_ends_in_an_extension_resolves_to_no_file_of_that_name() {
    let link = named_with_extensions().link();
    assert_eq!(
        unresolved(link.iter()),
        [
            ("sounds/x.ogg".to_owned(), None),
            ("sounds/y.MP3".to_owned(), None),
            ("sounds/z.oggx".to_owned(), None),
        ]
    );
}

#[test]
fn a_doubled_file_resolves_a_name_with_an_extension_and_the_extension_is_still_noted() {
    let set = with_index(
        vec![pack(
            10,
            &[
                (DEFINITIONS, plays(&["sounds/x.ogg"]).into_bytes()),
                ("sounds/x.ogg.ogg", vorbis()),
            ],
        )],
        &[],
    );
    let link = set.link();
    assert!(unresolved(link.iter()).is_empty());
    let noted: Vec<(Severity, String)> = of_code(link.iter(), "core/invalid_value")
        .iter()
        .map(|d| (d.severity, d.location.json_path.to_string()))
        .collect();
    assert_eq!(
        noted,
        [(Severity::Info, "sound_definitions/a/sounds/0".to_owned())]
    );
}

#[test]
fn a_pack_whose_audio_is_all_ignored_leaves_no_name_to_judge() {
    // Nothing to resolve against: the stack ships no file the client loads.
    let set = with_index(
        vec![pack(
            10,
            &[
                (DEFINITIONS, plays(&["sounds/x"]).into_bytes()),
                ("sounds/x.mp3", b"ID3".to_vec()),
                ("sounds/y.OGG", vorbis()),
                ("sounds/notes.json", b"{}".to_vec()),
            ],
        )],
        &[],
    );
    assert!(set.resource.sound_files().by_name.is_empty());
    let served = linked_user(vec![pack(
        10,
        &[
            (DEFINITIONS, plays(&["sounds/x"]).into_bytes()),
            ("sounds/x.mp3", b"ID3".to_vec()),
        ],
    )]);
    assert!(unresolved(served.iter()).is_empty());
}

#[test]
fn the_sounds_of_an_external_event_are_not_checked() {
    let text = r#"{"format_version": "1.20.20", "sound_definitions": {"a": {"external_event_name": "ev", "sounds": ["sounds/nope"]}}}"#;
    let set = with_index(
        vec![pack(10, &[(DEFINITIONS, text.as_bytes().to_vec())])],
        &[],
    );
    let link = set.link();
    let findings = judged(&set, &link);
    assert!(unresolved(findings.iter().copied()).is_empty());
    assert_eq!(
        of_code(findings.iter().copied(), "core/invalid_value").len(),
        1,
        "the definition's own error only"
    );
    assert_eq!(findings.len(), 1);
}

#[test]
fn a_name_too_long_for_the_lookup_buffer_is_unresolved_even_with_its_file() {
    let long = format!("sounds/{}", "a".repeat(1013));
    assert_eq!(long.len(), 1020);
    let fits = format!("sounds/{}", "a".repeat(1012));
    let (long_file, fits_file) = (format!("{long}.ogg"), format!("{fits}.ogg"));
    // Path limits of the pack layer may refuse such a file; the built-ins answer for it.
    let index: &'static [&'static str] = Box::leak(
        vec![
            &*Box::leak(long_file.into_boxed_str()),
            &*Box::leak(fits_file.into_boxed_str()),
        ]
        .into_boxed_slice(),
    );
    let set = with_index(
        vec![pack(
            10,
            &[(DEFINITIONS, plays(&[&long, &fits]).into_bytes())],
        )],
        index,
    );
    assert_eq!(unresolved(set.link().iter()), [(long, None)]);
}

/// A served pack whose definition plays `sounds/x`, a name none of its files has.
fn served() -> (Pack, PackOrigin) {
    (
        pack(
            10,
            &[
                (DEFINITIONS, PLAYS_X.as_bytes().to_vec()),
                ("sounds/other.ogg", Vec::new()),
            ],
        ),
        PackOrigin::User,
    )
}

#[test]
fn a_served_pack_s_own_listing_judges_no_name() {
    expect_clean(&stack_set(vec![served()], LoadOptions::default()).link());
}

/// A base-game pack that lists audio is the client's own files: the name is dangling. The
/// base-game pack is below the served one.
#[test]
fn a_dangling_name_is_unresolved_with_a_base_game_pack_that_lists_audio() {
    let client = (
        pack(20, &[("sounds/client.fsb", Vec::new())]),
        PackOrigin::Package,
    );
    let link = stack_set(vec![served(), client], LoadOptions::default()).link();
    assert_eq!(unresolved(link.iter()), [("sounds/x".to_owned(), None)]);
}

#[test]
fn a_base_game_pack_without_audio_judges_no_name() {
    let without = (
        pack(20, &[("sounds.json", b"{}".to_vec())]),
        PackOrigin::Package,
    );
    expect_clean(&stack_set(vec![served(), without], LoadOptions::default()).link());
}

/// Built-ins are the client's files too: they answer for `sounds/x`.
#[test]
fn built_ins_answer_for_the_clients_files() {
    let options = LoadOptions {
        built_ins: Some(Arc::new(Client)),
        ..LoadOptions::default()
    };
    expect_clean(&stack_set(vec![served()], options).link());
}
