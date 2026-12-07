//! Texture sets as written, and the chain that reads them.
//!
//! The chain is `v1_16_100 → v1_21_30 → v1_26_60`. The client has no upgrade path: each of its
//! three schemas reads only the documents whose `format_version` is exactly its version, and all
//! fill the same runtime value. The steps are therefore the identity; they exist so the newest
//! document is a single type. Texture sets have no beta struct.

pub mod v1_16_100;
pub mod v1_21_30;

use super::TextureSet;
use super::upgrade_document;
use bedrock_addon_core::document::{Document, Rejected};
use bedrock_addon_core::load::LoadContext;

/// The texture-set family of the version-chain machinery (hidden: only the loader names it).
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct TextureSetFamily;

bedrock_addon_core::version_chain! {
    family = TextureSetFamily;
    /// A texture set parsed by the struct its `format_version` selects, not upgraded.
    #[derive(Clone, Debug, PartialEq)]
    pub enum TextureSetHistory {
        /// Format 1.16.100 exactly: four layers.
        V1_16_100(v1_16_100::TextureSet),
        /// Format 1.21.30 exactly: the five layers, read by `JsonUtil`.
        V1_21_30(v1_21_30::TextureSet),
        /// Format 1.26.60 exactly: the newest document, read by Cereal, `color` required.
        V1_26_60(TextureSet),
    }
}

/// Runs the upgrade step of a document [`parse_as_written`](bedrock_addon_core::document::JsonDocument::parse_as_written) gave: the same result
/// [`TextureSet::parse`](bedrock_addon_core::document::Content::parse) gives for its file (the step
/// runs over the document, which holds the origin).
///
/// # Errors
///
/// Returns [`Rejected`](bedrock_addon_core::document::Rejected) when the upgrade step, or the
/// checks that follow it, find an error that stops the document from loading.
pub fn upgrade(
    document: Document<TextureSetHistory>,
    cx: &LoadContext,
) -> Result<Document<TextureSet>, Rejected> {
    upgrade_document(document, cx)
}
