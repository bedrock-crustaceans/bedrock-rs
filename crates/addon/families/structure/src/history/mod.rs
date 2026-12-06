//! The format 1 to 2 upgrade chain, hand-written because the files are binary NBT, not JSON.
//!
//! Formats differ in `block_indices`: [`v1::Structure`] holds two Lists of Int, [`Structure`] one
//! or two `IntArray`s. Format `N` is the chain's [`FormatVersion`] `N.0.0`.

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

/// A structure as written, not upgraded.
#[derive(Clone, Debug, PartialEq)]
pub enum StructureHistory {
    V1(v1::Structure),
    V2(Structure),
}

impl StructureHistory {
    fn version(&self) -> FormatVersion {
        match self {
            Self::V1(_) => <v1::Structure as Versioned>::VERSION,
            Self::V2(_) => <Structure as Versioned>::VERSION,
        }
    }
}

impl Versioned for Structure {
    const VERSION: FormatVersion = FormatVersion::new(2, 0, 0);
}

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
            let (mut structure, packed) = v1::read(root, cx)?;
            let compression = structure.layout.compression;
            structure.layout =
                read::layout(structure.tree(), file, bytes, consumed, compression, packed);
            StructureHistory::V1(structure)
        } else {
            let (mut structure, packed) = read::structure(root, cx)?;
            let compression = structure.layout.compression;
            structure.layout =
                read::layout(structure.tree(), file, bytes, consumed, compression, packed);
            StructureHistory::V2(structure)
        },
    )
}

/// Reads one structure file as written, not upgraded; [`upgrade`] completes
/// [`Structure::parse`](bedrock_addon_core::document::Content::parse).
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

/// Runs the upgrade steps of a structure [`parse_as_written`] gave, then the crate's index notes.
///
/// # Errors
///
/// Never; the `Result` is the shape of every family's `upgrade`.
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
