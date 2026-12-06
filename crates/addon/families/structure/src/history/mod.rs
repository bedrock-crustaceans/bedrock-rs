//! The structure format as older files write it, and the step that upgrades it to
//! [`Structure`].
//!
//! The chain is `v1 → v2`. `StructureTemplateData::load` (libminecraftpe 1.26.70.26,
//! 0x1b79ad38) reads `format_version` with `getInt`: 0 (absent, or not an Int) is the
//! required-field error, a negative value is "smaller than the current version", 3 and above
//! is "larger" (the compare is `cmp #3; b.lt`), and 1 and 2 load. The game writes 2
//! (`StructureTemplateData::save`, 0x1b79af90).
//!
//! What differs is `block_indices` (`_parseBlockIndices`, 0x1b7a24ac): format 1 is a List of
//! exactly two Lists of Int ([`v1::Structure`]); format 2 is a List of one or two `IntArray`s
//! ([`Structure`]), the second only when the structure has one. The upgrade step carries the
//! layers over and drops a second layer of all -1, which is what the game's own load does.
//!
//! # Format versions
//!
//! A structure's integer format `N` is the chain's [`FormatVersion`](bedrock_addon_core::version::FormatVersion)
//! `N.0.0`, so [`v1::Structure`] is `1.0.0` and [`Structure`] is `2.0.0`.
//!
//! # Why not `version_chain!`
//!
//! The macro and `bedrock_addon_core::versioning`'s pipeline parse a JSON payload
//! (`VersionStruct::parse` takes a `JsonSlice`) selected by a `format_version` string. A
//! structure is binary NBT with an Int `format_version`, so the chain uses the pipeline's
//! typed pieces that do not depend on JSON (`Versioned` and `Upgrade`) and hand-writes what the
//! macro generates: [`StructureHistory`] (the as-written structs), [`parse_as_written`] (the
//! history) and [`upgrade`] (the newest).

pub mod v1;

use nbtx::Value;

use crate::{Structure, read};
use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics};
use bedrock_addon_core::document::{Document, Origin, Rejected, VersionInfo};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackPath, PackRef, PackSide};
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Reading, Upgrade, UpgradeCx, Versioned};

/// A structure parsed by the struct its `format_version` selects, not upgraded.
#[derive(Clone, Debug, PartialEq)]
pub enum StructureHistory {
    /// Format 1: two lists of Int in `block_indices`.
    V1(v1::Structure),
    /// Format 2: the newest.
    V2(Structure),
}

impl StructureHistory {
    /// The `format_version` the structure was written at.
    fn version(&self) -> FormatVersion {
        match self {
            Self::V1(_) => <v1::Structure as Versioned>::VERSION,
            Self::V2(_) => <Structure as Versioned>::VERSION,
        }
    }
}

impl Versioned for Structure {
    /// The one source of format 2: [`Structure::FORMAT_VERSION`] is its major.
    const VERSION: FormatVersion = FormatVersion::new(2, 0, 0);
}

/// Reads `bytes` as written: the struct of the file's `format_version`, or the finding that
/// refuses the file.
pub(crate) fn read_history(
    bytes: &[u8],
    cx: &LoadContext,
) -> Result<StructureHistory, Box<Diagnostic>> {
    let (file, consumed) = read::decode(bytes)?;
    let Value::Compound(root) = &file.value else {
        return Err(read::malformed("the root tag is not a compound".to_owned()));
    };
    Ok(
        if read::format_version(root)? == v1::Structure::FORMAT_VERSION {
            let mut structure = v1::read(root, cx)?;
            structure.layout = read::layout(&structure.tree(), file, bytes, consumed);
            StructureHistory::V1(structure)
        } else {
            let mut structure = read::structure(root, cx)?;
            structure.layout = read::layout(&structure.tree(), file, bytes, consumed);
            StructureHistory::V2(structure)
        },
    )
}

/// Reads one structure file as written: the struct its `format_version` selects, not upgraded.
/// [`upgrade`] gives what [`Structure::parse`](bedrock_addon_core::document::Content::parse)
/// gives for the file.
///
/// # Errors
///
/// Returns [`Rejected`] when the file is not a structure the game loads; it carries the finding.
pub fn parse_as_written(
    pack: PackRef,
    side: PackSide,
    path: &PackPath,
    bytes: &[u8],
    cx: &LoadContext,
) -> Result<Document<StructureHistory>, Rejected> {
    let origin = Origin::file(pack, side, path.clone());
    match read_history(bytes, cx) {
        Ok(history) => {
            let version = history.version();
            let info = VersionInfo::new(Some(version), false, version, version, false);
            Ok(Document::new(history, origin, info, Diagnostics::default()))
        }
        Err(finding) => {
            let mut diagnostics = Diagnostics::default();
            diagnostics.push(*finding);
            diagnostics.locate(&origin);
            Err(Rejected::new(origin, diagnostics))
        }
    }
}

/// Runs the upgrade steps of a structure [`parse_as_written`] gave: the format 1 step, then
/// the crate's own notes on the indices.
///
/// # Errors
///
/// Never in this chain: the step does not refuse. The `Result` is the shape of every family's
/// `upgrade`.
pub fn upgrade(
    document: Document<StructureHistory>,
    cx: &LoadContext,
) -> Result<Document<Structure>, Rejected> {
    let (history, origin, version, mut diagnostics) = document.into_parsed_parts();
    let (structure, upgraded) = match history {
        StructureHistory::V2(structure) => (structure, false),
        StructureHistory::V1(old) => {
            let mut upgrade_cx = UpgradeCx {
                load: cx,
                original_version: version.effective,
                identifier: "",
                actor_type: ActorType::Mob,
                skip_section_a: false,
                reading: Reading::OWN,
                diagnostics: &mut diagnostics,
            };
            (old.upgrade(&mut upgrade_cx), true)
        }
    };
    let mut notes = crate::validate::index_notes(&structure);
    notes.locate(&origin);
    diagnostics.extend(notes);
    let info = VersionInfo::new(
        version.written,
        false,
        version.effective,
        version.parsed_as,
        upgraded,
    );
    Ok(Document::new(structure, origin, info, diagnostics))
}

/// Reads and upgrades `bytes` with no pack: the structure, or `None` with the finding that
/// refused it, and every finding.
pub(crate) fn load(bytes: &[u8], cx: &LoadContext) -> (Option<Structure>, Diagnostics) {
    let path = PackPath::from_static("structures/validate.mcstructure");
    let document = parse_as_written(PackRef::app_data(), PackSide::Behavior, &path, bytes, cx)
        .and_then(|document| upgrade(document, cx));
    match document {
        Ok(document) => {
            let diagnostics = document.diagnostics().clone();
            (Some(document.into_value()), diagnostics)
        }
        Err(rejected) => (None, rejected.diagnostics.clone()),
    }
}
