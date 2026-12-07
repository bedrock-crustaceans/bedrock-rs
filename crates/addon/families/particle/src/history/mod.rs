//! The particle document as written below format 1.26.70, and the steps that upgrade it to
//! [`super::ParticleEffect`].
//!
//! The chain is the game's: `v1_10_0 → v1_20_80 → v1_26_70`. [`v1_10_0::ParticleEffect`]
//! parses `[1.10.0, 1.20.80)` by the rules of the game's legacy parser, and its `Upgrade`
//! impl is the conversion the game runs on it. [`v1_20_80::ParticleEffect`] parses
//! `[1.20.80, 1.26.70)`; the newest slice reads the same JSON, and the step to it changes no
//! value. A document from 1.26.70 up to the engine version parses as
//! [`super::ParticleEffect`] and runs no step. Below 1.10.0 a document is not loaded.
//! Particles have no struct for the game's experimental builds.

pub mod v1_10_0;
pub mod v1_20_80;

use super::ParticleEffect;
use bedrock_addon_core::document::{Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::{Upgrade, UpgradeCx};

/// The particle family of the version-chain machinery (hidden: only the loaders name it).
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct ParticleFamily;

bedrock_addon_core::version_chain! {
    family = ParticleFamily;
    /// A particle document parsed by the struct its `format_version` selects, not upgraded.
    #[derive(Clone, Debug, PartialEq)]
    pub enum ParticleHistory {
        /// Format 1.10.0 up to, not including, 1.20.80.
        V1_10_0(v1_10_0::ParticleEffect),
        /// Format 1.20.80 up to, not including, 1.26.70.
        V1_20_80(v1_20_80::ParticleEffect),
        /// Format 1.26.70 and later: the newest document.
        V1_26_70(ParticleEffect),
    }
}

/// The step from 1.20.80 to 1.26.70: every member moves unchanged, for the newest slice reads
/// the same JSON (the game's step copies each value into the representation of the new slice
/// and changes none).
impl Upgrade for v1_20_80::ParticleEffect {
    type Next = ParticleEffect;
    fn upgrade(self, _: &mut UpgradeCx<'_>) -> ParticleEffect {
        self.into_format()
    }
}

/// Runs the upgrade step of a document [`ParticleEffect::parse_as_written`](bedrock_addon_core::document::JsonDocument::parse_as_written) gave: the same
/// result [`ParticleEffect::parse`](bedrock_addon_core::document::Content::parse) gives for its file.
///
/// # Errors
///
/// Returns [`Rejected`] when an upgrade step or a check refuses the document; it carries every
/// finding about the file.
pub fn upgrade(
    document: Document<ParticleHistory>,
    cx: &LoadContext,
) -> Result<Document<ParticleEffect>, Rejected> {
    super::upgrade_document(document, cx)
}
