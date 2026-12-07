//! Shifts: a behaviour pack's `shifts.json` with the `minecraft:shifts` payload (new in
//! 1.26.70), the named, ordered lists of steps the server keeps for the client's texture shifts.
//! One stable struct at 1.26.20; no other version, `"beta"` included, has a parser. The file is
//! read strictly (an unknown member, a wrong type or a failed constraint rejects the whole file).
//!
//! Only behaviour packs are read. The game reads the file through the server's pack manager,
//! which holds no resource pack, and the loader never tests the pack type itself; no build was
//! run to see a resource pack's file refused.
//!
//! The client's texture-shift checks ("Collection [%s] should have at least two steps to shift
//! between", "Texture shift material [%s] references unknown collection [%s]") are not ported:
//! they run on client-side materials, which no pack file creates in 1.26.70, and are not
//! load-time lines of this file. The server accepts a collection of any number of steps.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod codes;
mod read;
mod types;
mod validate;

use indexmap::IndexMap;

use bedrock_addon_core::diagnostic::{Diagnostic, Phase, Severity};
use bedrock_addon_core::document::{
    CombineRule, Contribution, Definition, Document, JsonDocument, JsonPlaced, NoBeta, Origin,
    PackTie, Registry, RegistryBuilder,
};
use bedrock_addon_core::id::kind;
use bedrock_addon_core::load::{self, CollectionLoader, DocumentSource, FileCopy, StackCx, Walk};
use bedrock_addon_core::pack_identity::{PackPath, PackSide};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    BelowFloor, Envelope, EnvelopeCheck, Family, InputKind, Loaded, MissingVersion, NoComponents,
    Reading, Single, StructIndex, ValidateCx,
};

pub use types::{ShiftCollection, ShiftsFile};

/// The version of the one struct, and of the one slice: the document's format is 1.26.20.
pub(crate) const FLOOR: FormatVersion = bedrock_addon_core::version::known::V1_26_20;

/// The shifts family of the version-chain machinery (public only as `JsonDocument::Family`).
#[derive(Clone, Copy, Debug)]
#[doc(hidden)]
pub struct ShiftsFamily;

impl Family for ShiftsFamily {
    const NAME: &'static str = "shifts";
    const PAYLOAD_KEY: &'static str = "minecraft:shifts";
    // The one slice covers `[1.26.20, end]`, where the end is the game's current version: the
    // engine version closes it.
    const FLOOR: FormatVersion = FLOOR;
    const ENVELOPE: Envelope = Envelope {
        // The loader reads the document as JSON input: the version as the game reads it from the
        // text, and `null` members rejected.
        input: InputKind::Document,
        check: EnvelopeCheck::From(FLOOR),
        // The game's loader is given no caller version, so a file without `format_version` is
        // rejected.
        missing: MissingVersion::REJECT,
        // Below the first slice the versioned loader has no parser at all.
        below_floor: BelowFloor::NoParser,
        ..Envelope::DEFAULT
    };
    type Latest = ShiftsFile;
    // No Beta slice: `"beta"` has no parser.
    type Beta = std::convert::Infallible;
    type Component = NoComponents;
    type History = Single<Self>;

    /// The document-input profile, its scalars read strictly as the game's mask `0xfffc`
    /// reads them: a member takes its own JSON type alone.
    fn reading(_: StructIndex, _: DocumentSource) -> Reading {
        ShiftsFamily::ENVELOPE.input.profile().strict()
    }

    fn validate(v: &mut Loaded<Self>, cx: &mut ValidateCx<'_>) {
        let Loaded::Stable(file) = v else { return };
        validate::validate(file, cx);
    }
}

/// The one path the server reads shifts from: `shifts.json` at the root of a pack. The game
/// names this one file; it never lists a directory.
pub(crate) const SHIFTS_PATH: &str = "shifts.json";

impl JsonDocument for ShiftsFile {
    type Family = ShiftsFamily;
    /// The behaviour side only (see the crate documentation).
    const SIDES: &'static [PackSide] = &[PackSide::Behavior];
}

impl bedrock_addon_core::__private::Sealed for ShiftCollection {}

/// A collection of the file: a hand `Definition`, as the file holds several.
impl Definition for ShiftCollection {
    type Kind = kind::ShiftCollection;
    type File = ShiftsFile;
    type Beta = NoBeta<kind::ShiftCollection>;
}

impl JsonPlaced for ShiftsFile {
    /// `shifts.json` at the root of the behaviour pack.
    fn place(&self) -> PackPath {
        PackPath::from_static(SHIFTS_PATH)
    }
}

/// The walk of `bp.shifts()`: the one root file of each pack, lowest pack first as the game
/// visits its stack (it walks it from the last pack to the first).
const WALK: Walk = Walk::exact_files(&[SHIFTS_PATH]);

/// The information of a collection a later one replaces whole, at the replaced collection's file.
fn overridden(replaced: &Origin, name: &str) -> Diagnostic {
    Diagnostic::of(codes::OVERRIDDEN.with([name]))
        .severity(Severity::Info)
        .phase(Phase::Validate)
        .in_file(replaced)
}

/// Combines the files, lowest pack first: per collection name the last registered one wins, as
/// the game's registry replaces a name's steps wholesale (never merging them), each replaced one
/// noted. A file that failed registers nothing and closes with the game's "Failed to load".
fn combine(parsed: Vec<FileCopy<ShiftsFile>>, stack: &StackCx<'_>) -> Registry<ShiftCollection> {
    // The ties inside one pack are the later entry's: a name listed twice in one file, or in
    // a pack's one file, replaces the earlier one the same way.
    let mut builder = RegistryBuilder::new(
        CombineRule::top_wins().within_pack(PackTie::last(None)),
        CombineRule::top_wins(),
        stack.options,
    );
    // The origin of the collection each name is registered with so far.
    let mut registered: IndexMap<String, Origin> = IndexMap::new();
    for (_, file) in parsed {
        let file = match file {
            Ok(file) => file,
            Err(rejected) => {
                // The game names the pack by its name and version, `<name>_<version>`.
                let pack = format!(
                    "{}_{}",
                    rejected.origin.pack.name(),
                    rejected.origin.pack.id().version
                );
                let closing = Diagnostic::of(codes::FAILED_TO_LOAD.with([pack.as_str()]))
                    .phase(Phase::Validate)
                    .in_file(&rejected.origin);
                builder.push(Contribution::Rejected(None, rejected));
                builder.push_diagnostic(closing);
                continue;
            }
        };
        let (origin, version) = (file.origin().clone(), file.version().clone());
        let mut file_findings = Some(file.diagnostics().clone());
        for entry in file.into_value().collections {
            let name = entry.collection.clone();
            let id = entry.id();
            let entry_origin = Origin::new(
                origin.pack.clone(),
                origin.side,
                origin.path.clone(),
                Some(name.clone().into_boxed_str()),
                Vec::new(),
            );
            // The file's own findings travel with its first collection.
            let diagnostics = file_findings.take().unwrap_or_default();
            if let Some(replaced) = registered.insert(name.clone(), entry_origin.clone()) {
                builder.push_diagnostic(overridden(&replaced, &name));
            }
            let document = Document::new(entry, entry_origin, version.clone(), diagnostics);
            builder.push(Contribution::Stable(id, document));
        }
        // A file with no collection keeps its findings with the registry's.
        if let Some(findings) = file_findings {
            for finding in findings {
                builder.push_diagnostic(finding);
            }
        }
    }
    builder.finish()
}

/// The loader of `bp.shifts()`: each pack's `shifts.json`, parsed whole, and the family's
/// combine into one registry of the collections (the file holds several).
#[doc(hidden)]
pub const LOADER: CollectionLoader<Registry<ShiftCollection>, FileCopy<ShiftsFile>> =
    load::merged::<ShiftsFile, _>(WALK, combine);

#[cfg(test)]
mod reading_table {
    //! The family's reading table: what the pipeline reads each of its files and structs by.

    use bedrock_addon_core::versioning::testing::{assert_reading_table, reading_table};

    #[test]
    fn shifts_reads_as_pinned() {
        assert_reading_table(
            "shifts::ShiftsFamily",
            &reading_table::<super::ShiftsFamily>(),
            r"
                text: Document, clamps beyond a double: false, duplicates kept in: []
                envelope: From(FormatVersion { major: 1, minor: 26, patch: 20 })
                missing version: rejected: NoValidVersion
                below floor: NoParser
                empty document: Error
                1.26.20..=1.26.20 (0..=0): json Rejected/Strict/Error/Error/reports/fatal/Refuse, mcb Own/Strict/Error/Error/reports/fatal/Refuse
            ",
        );
    }
}
