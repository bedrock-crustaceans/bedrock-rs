//! The loader constructors `registry`, `files` and `merged`, checked against the hand loader
//! a family had before them.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics};
use bedrock_addon_core::document::{CombineRule, Document, Notice, Origin, Rejected};
use bedrock_addon_core::document::{
    Contribution, Files, FilesBuilder, FilesRule, Registry, RegistryBuilder,
};
use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::load::StackCx;
use bedrock_addon_core::load::{CollectionLoader, FileCopy, LoadOptions, Walk, WalkFile};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::{PackRef, PackSide};
use bedrock_addon_core::versioning::{Family, Loaded};

use super::common::*;

/// The whole loader of the toy family: one line.
const GLINTS: CollectionLoader<Registry<Glint>, Contribution<Glint>> =
    bedrock_addon_core::load::registry::<Glint>(Walk::json_tree_in(&["glints"]));

/// A loader that reads every copy of `notes.txt`, the top pack's winning.
const NOTES: CollectionLoader<Files<Notes>, FileCopy<Notes>> =
    bedrock_addon_core::load::files::<Notes>(Walk::exact_files(&["notes.txt"]));

/// The notes of every pack, joined top pack first.
fn join_notes(parsed: Vec<FileCopy<Notes>>, _: &StackCx<'_>) -> String {
    let mut notes: Vec<_> = parsed
        .into_iter()
        .filter_map(|(_, copy)| copy.ok())
        .map(|document| (document.origin().pack.index(), document.into_value().0))
        .collect();
    notes.sort();
    notes
        .into_iter()
        .map(|(_, text)| text)
        .collect::<Vec<_>>()
        .join("|")
}

const JOINED_NOTES: CollectionLoader<String, FileCopy<Notes>> =
    bedrock_addon_core::load::merged::<Notes, String>(
        Walk::exact_files(&["notes.txt"]),
        join_notes,
    );

/// The walk's files, bottom pack first: pack 2's spark, pack 1's failing spark and an ember
/// glint, pack 0's spark at another level, in a subpack.
fn walked() -> Vec<WalkFile> {
    let file = |pack_index: usize, path: &'static str, key: &'static str, text: String| WalkFile {
        pack: pack(pack_index),
        side: PackSide::Resource,
        path: PackPath::from_static(path),
        key: PackPath::from_static(key),
        bytes: bytes::Bytes::from(text.into_bytes()),
    };
    let glint = |id: &str, level: &str| {
        format!(
            r#"{{"format_version": "1.0.0", "demo:glint": {{"description": {{"identifier": "{id}"}}, "level": {level}}}}}"#
        )
    };
    vec![
        file(
            2,
            "glints/demo/spark.json",
            "glints/demo/spark.json",
            glint("demo:spark", "1"),
        ),
        file(
            1,
            "glints/demo/spark.json",
            "glints/demo/spark.json",
            glint("demo:spark", "\"high\""),
        ),
        file(
            1,
            "glints/demo/ember.json",
            "glints/demo/ember.json",
            glint("demo:ember", "2"),
        ),
        file(
            0,
            "subpacks/hd/glints/demo/spark.json",
            "glints/demo/spark.json",
            glint("demo:spark", "9"),
        ),
    ]
}

/// The finding of an unreadable file, as voxel shape spells it.
fn malformed() -> Diagnostic {
    Diagnostic::of(bedrock_addon_core::diagnostic::builders::syntax(
        "not UTF-8 JSON within the nesting limit",
    ))
}

/// The hand loader's file step voxel shape had before `load::registry` (its `parse_file`),
/// kept as it was but for the family and the struct: the oracle the generic loader is checked
/// against.
fn parse_file(
    pack: PackRef,
    side: PackSide,
    path: &PackPath,
    bytes: &[u8],
    cx: &LoadContext,
) -> Result<Document<Glint>, Rejected> {
    use bedrock_addon_core::versioning::load_file;
    use bedrock_addon_json::Prepared;
    let origin = Origin::file(pack, side, path.clone());
    // The BOM is blanked, not cut, so every span is an offset into the file as written.
    let Ok(prepared) = Prepared::new(bytes) else {
        let mut diagnostics = Diagnostics::default();
        diagnostics.push(malformed());
        <single::GlintFamily as Family>::close(&mut diagnostics, None, path, true);
        return Err(Rejected::located(origin, diagnostics));
    };
    let document = prepared.slice();
    let outcome = load_file::<single::GlintFamily>(document, path, cx);
    let mut diagnostics = outcome.diagnostics;
    diagnostics.locate(&origin);
    match outcome.value {
        Some(Loaded::Stable(shape)) => {
            Ok(Document::new(shape, origin, outcome.version, diagnostics))
        }
        _ => Err(Rejected::new(origin, diagnostics)),
    }
}

/// The walk step of that hand loader.
fn hand_parse(file: &WalkFile, cx: &LoadContext) -> Contribution<Glint> {
    match parse_file(file.pack.clone(), file.side, &file.path, &file.bytes, cx) {
        Ok(document) => Contribution::Stable(document.description.identifier.clone(), document),
        Err(rejected) => Contribution::Rejected(None, rejected),
    }
}

fn hand_combine(parsed: Vec<Contribution<Glint>>, stack: &StackCx<'_>) -> Registry<Glint> {
    RegistryBuilder::combine(
        parsed,
        CombineRule::LastLoadedWins {
            replaced: Some(Notice::shadowed()),
        },
        CombineRule::top_wins(),
        stack.options,
    )
}

/// Each identifier's effective origin and value, the rejections' origins, every finding.
type Summary = (Vec<(String, Origin, Glint)>, Vec<Origin>, Vec<Diagnostic>);

/// What a registry holds, for comparing two: each identifier's effective origin and value, the
/// rejections' origins and every finding.
fn summary(registry: &Registry<Glint>) -> Summary {
    (
        registry
            .iter()
            .map(|(id, document)| {
                (
                    id.to_string(),
                    document.origin().clone(),
                    document.value().clone(),
                )
            })
            .collect(),
        registry
            .rejected()
            .iter()
            .map(|r| r.origin.clone())
            .collect(),
        registry.diagnostics().cloned().collect(),
    )
}

/// Files of pack 1 that fail early: no text, a malformed version, no payload.
fn early_failures() -> Vec<WalkFile> {
    let file = |path: &'static str, bytes: &'static [u8]| WalkFile {
        pack: pack(1),
        side: PackSide::Resource,
        path: PackPath::from_static(path),
        key: PackPath::from_static(path),
        bytes: bytes::Bytes::from_static(bytes),
    };
    vec![
        file("glints/demo/binary.json", &[0xff, 0xfe, 0x00]),
        file(
            "glints/demo/version.json",
            br#"{"format_version": "one", "demo:glint": {"description": {"identifier": "demo:a"}, "level": 1}}"#,
        ),
        file("glints/demo/empty.json", br#"{"format_version": "1.0.0"}"#),
    ]
}

/// Each file's contribution through the generic loader equals the hand loader's, but for one
/// difference: a rejected file names the identifier its payload gave (`Some`, when it got as
/// far as the payload) where voxel shape's loader names none. Under voxel shape's rule
/// (`LastLoadedWins`) a rejection's identifier is never read, so the registries are equal.
#[test]
fn registry_contributions_equal_the_hand_loader_but_for_a_rejected_identifier() {
    let load = LoadContext::detached();
    let mut files = walked();
    files.extend(early_failures());
    let mut named = Vec::new();
    for file in &files {
        match ((GLINTS.parse)(file, &load), hand_parse(file, &load)) {
            (Contribution::Stable(id, generic), Contribution::Stable(hand_id, hand)) => {
                assert_eq!(id, hand_id);
                assert_eq!(generic, hand, "{}", file.path);
            }
            (Contribution::Rejected(id, generic), Contribution::Rejected(None, hand)) => {
                assert_eq!(generic.origin, hand.origin);
                assert_eq!(generic.diagnostics, hand.diagnostics, "{}", file.path);
                named.push((file.path.as_str().to_owned(), id.map(|id| id.to_string())));
            }
            (generic, hand) => panic!("{}: {generic:?} against {hand:?}", file.path),
        }
    }
    assert_eq!(
        named,
        [
            (
                "glints/demo/spark.json".to_owned(),
                Some("demo:spark".to_owned())
            ),
            ("glints/demo/binary.json".to_owned(), None),
            ("glints/demo/version.json".to_owned(), None),
            ("glints/demo/empty.json".to_owned(), None),
        ],
        "the payload's identifier of a file that got as far as its payload, else none"
    );
}

/// The walked glints combined by the generic registry loader.
fn generic_registry() -> Registry<Glint> {
    let options = LoadOptions::default();
    let packs = stack();
    let cx = StackCx::new(&options, &packs);
    let load = LoadContext::detached();
    (GLINTS.combine)(
        walked().iter().map(|f| (GLINTS.parse)(f, &load)).collect(),
        &cx,
    )
}

#[test]
fn registry_loads_a_json_definition_as_the_hand_written_loader_does() {
    let options = LoadOptions::default();
    let packs = stack();
    let cx = StackCx::new(&options, &packs);
    let load = LoadContext::detached();
    let files = walked();
    let hand = hand_combine(files.iter().map(|f| hand_parse(f, &load)).collect(), &cx);
    assert_eq!(summary(&generic_registry()), summary(&hand));
}

/// The same with the files that fail before their payload is read.
#[test]
fn registry_combines_files_that_fail_early_as_the_hand_written_loader_does() {
    let options = LoadOptions::default();
    let packs = stack();
    let cx = StackCx::new(&options, &packs);
    let load = LoadContext::detached();
    let files = walked();
    let mut failing = files.clone();
    failing.extend(early_failures());
    assert_eq!(
        summary(&(GLINTS.combine)(
            failing.iter().map(|f| (GLINTS.parse)(f, &load)).collect(),
            &cx
        )),
        summary(&hand_combine(
            failing.iter().map(|f| hand_parse(f, &load)).collect(),
            &cx
        ))
    );
}

/// Last loaded wins: pack 0's subpack copy, at level 9, in its own file; the failed copy is
/// rejected.
#[test]
fn registry_keeps_the_last_loaded_copy_of_a_definition() {
    let generic = generic_registry();
    let spark = generic
        .get(&BlockId::parse("demo:spark"))
        .expect("registered");
    assert_eq!(spark.level, 9);
    assert_eq!(
        spark.origin().path.as_str(),
        "subpacks/hd/glints/demo/spark.json"
    );
    assert_eq!(spark.origin().pack, pack(0));
    assert_eq!(
        generic.get(&BlockId::parse("demo:ember")).map(|d| d.level),
        Some(2)
    );
    assert_eq!(generic.rejected().len(), 1);
}

/// The family's rule: each replaced glint noted.
#[test]
fn registry_notes_each_replaced_definition() {
    assert!(
        generic_registry()
            .diagnostics()
            .any(|d| d.code.id() == "core/shadowed_definition"),
        "the family's rule: each replaced glint noted"
    );
}

#[test]
fn a_registry_loader_walks_its_directories_and_needs_nothing() {
    assert!(GLINTS.needs.is_empty() && GLINTS.then.is_none());
    assert_eq!(GLINTS.walk.directories, ["glints"]);
}

#[test]
fn a_failed_definition_names_the_identifier_its_payload_gave() {
    let load = LoadContext::detached();
    let failing = &walked()[1];
    let Contribution::Rejected(id, rejected) = (GLINTS.parse)(failing, &load) else {
        panic!("level is no u8")
    };
    assert_eq!(id, Some(BlockId::parse("demo:spark")));
    assert_eq!(
        rejected.origin,
        Origin::file(pack(1), PackSide::Resource, failing.path.clone())
    );
}

#[test]
fn a_failed_definition_names_no_identifier_before_its_version_is_read() {
    let load = LoadContext::detached();
    let mut file = walked()[1].clone();
    file.bytes = bytes::Bytes::from_static(
        br#"{"format_version": "one", "demo:glint": {"description": {"identifier": "demo:spark"}, "level": 1}}"#,
    );
    let Contribution::Rejected(id, _) = (GLINTS.parse)(&file, &load) else {
        panic!("the version is malformed")
    };
    assert_eq!(id, None, "the identity is read after the version");
}

/// Pack 1's notes at the root and pack 0's in a subpack, each parsed by the files loader.
fn parsed_notes() -> Vec<FileCopy<Notes>> {
    let load = LoadContext::detached();
    let note = |index: usize, path: &'static str, text: &'static str| WalkFile {
        pack: pack(index),
        side: PackSide::Resource,
        path: PackPath::from_static(path),
        key: PackPath::from_static("notes.txt"),
        bytes: bytes::Bytes::from_static(text.as_bytes()),
    };
    let files = [
        note(1, "notes.txt", "low"),
        note(0, "subpacks/hd/notes.txt", "top"),
    ];
    files.iter().map(|f| (NOTES.parse)(f, &load)).collect()
}

#[test]
fn files_keys_each_copy_by_its_path_in_its_pack() {
    let parsed = parsed_notes();
    let (key, copy) = &parsed[1];
    assert_eq!(key.as_str(), "notes.txt");
    let document = copy.as_ref().expect("parses");
    assert_eq!(
        *document.origin(),
        Origin::file(
            pack(0),
            PackSide::Resource,
            PackPath::from_static("subpacks/hd/notes.txt")
        ),
        "the file in its own pack, not read on its own"
    );
}

/// The top pack's copy wins, as the hand builder's rule has it.
#[test]
fn files_keeps_the_top_pack_s_copy_as_the_hand_builder_does() {
    let options = LoadOptions::default();
    let packs = stack();
    let cx = StackCx::new(&options, &packs);
    let parsed = parsed_notes();
    let hand = FilesBuilder::combine(parsed.clone(), FilesRule::TopWins, &options);
    let generic = (NOTES.combine)(parsed.clone(), &cx);
    let top = generic
        .get(&PackPath::from_static("notes.txt"))
        .expect("one file");
    assert_eq!(top.value().0, "top");
    assert_eq!(
        hand.get(&PackPath::from_static("notes.txt"))
            .map(|d| d.origin().clone()),
        Some(top.origin().clone())
    );
}

#[test]
fn merged_combines_every_copy_by_the_family_s_function() {
    let options = LoadOptions::default();
    let packs = stack();
    let cx = StackCx::new(&options, &packs);
    assert_eq!((JOINED_NOTES.combine)(parsed_notes(), &cx), "top|low");
}

const EMBERS: CollectionLoader<Files<Ember>, FileCopy<Ember>> =
    bedrock_addon_core::load::files::<Ember>(Walk::exact_files(&["embers.json"]));

/// The heat of every ember that loaded, and how many copies failed.
fn sum_heat(parsed: Vec<FileCopy<Ember>>, _: &StackCx<'_>) -> (u32, usize) {
    let failed = parsed.iter().filter(|(_, copy)| copy.is_err()).count();
    let heat = parsed
        .into_iter()
        .filter_map(|(_, copy)| copy.ok())
        .map(|document| u32::from(document.heat))
        .sum();
    (heat, failed)
}

const ALL_EMBERS: CollectionLoader<(u32, usize), FileCopy<Ember>> =
    bedrock_addon_core::load::merged::<Ember, _>(Walk::exact_files(&["embers.json"]), sum_heat);

/// Pack 1's ember at the root, and pack 0's in a subpack, on the resource side (`Ember` is
/// read on its own as a behaviour file), whose heat is no `u8`.
fn embers() -> [WalkFile; 2] {
    let file = |index: usize, path: &'static str, text: &'static str| WalkFile {
        pack: pack(index),
        side: PackSide::Resource,
        path: PackPath::from_static(path),
        key: PackPath::from_static("embers.json"),
        bytes: bytes::Bytes::from_static(text.as_bytes()),
    };
    [
        file(
            1,
            "embers.json",
            r#"{"format_version": "1.2.0", "demo:ember": {"heat": 3}}"#,
        ),
        file(
            0,
            "subpacks/hd/embers.json",
            r#"{"format_version": "1.2.0", "demo:ember": {"heat": "hot"}}"#,
        ),
    ]
}

/// The failing copy is rejected in the walked file: its pack, its side and its subpack path,
/// on the rejection and on every finding.
fn assert_rejected_in_its_subpack(copy: &FileCopy<Ember>) {
    let (key, copy) = copy;
    assert_eq!(
        key.as_str(),
        "embers.json",
        "keyed without the subpack folder"
    );
    let rejected = copy.as_ref().expect_err("heat is no u8");
    let walked = Origin::file(
        pack(0),
        PackSide::Resource,
        PackPath::from_static("subpacks/hd/embers.json"),
    );
    assert_eq!(rejected.origin, walked);
    assert!(!rejected.diagnostics.is_empty());
    for finding in &rejected.diagnostics {
        assert_eq!(finding.location.pack, Some(pack(0)), "{finding:?}");
        assert_eq!(
            finding.location.path,
            Some(walked.path.clone()),
            "{finding:?}"
        );
    }
}

#[test]
fn files_puts_a_failed_json_document_in_its_subpack_file() {
    let options = LoadOptions::default();
    let packs = stack();
    let cx = StackCx::new(&options, &packs);
    let load = LoadContext::detached();
    let parsed: Vec<_> = embers().iter().map(|f| (EMBERS.parse)(f, &load)).collect();
    assert_rejected_in_its_subpack(&parsed[1]);
    let loaded = parsed[0].1.as_ref().expect("loads");
    assert_eq!(loaded.origin().pack, pack(1));
    assert_eq!(loaded.origin().side, PackSide::Resource, "the walked side");
    let files = (EMBERS.combine)(parsed, &cx);
    assert!(
        files
            .rejected()
            .iter()
            .any(|r| r.origin.path.as_str() == "subpacks/hd/embers.json"),
        "the rejection is kept in its file"
    );
}

#[test]
fn merged_puts_a_failed_json_document_in_its_subpack_file() {
    let options = LoadOptions::default();
    let packs = stack();
    let cx = StackCx::new(&options, &packs);
    let load = LoadContext::detached();
    let parsed: Vec<_> = embers()
        .iter()
        .map(|f| (ALL_EMBERS.parse)(f, &load))
        .collect();
    assert_rejected_in_its_subpack(&parsed[1]);
    assert_eq!((ALL_EMBERS.combine)(parsed, &cx), (3, 1));
}
