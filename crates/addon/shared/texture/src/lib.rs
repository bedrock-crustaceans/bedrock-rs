//! What the texture families and the link pass share of a stack's images, defined once: the
//! files of a stack as the texture rules see them ([`files`]), the headers of the image
//! formats the game reads ([`image`]) and the PNG header ([`png`]), which the pack icon lints,
//! the glyph sheet lint and the skin pack's creator rule read too. No byte of an image is
//! decoded past its header.
//!
//! `bedrock_addon::shared::texture` re-exports the crate.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod files;
pub mod image;
pub mod png;

pub use png::{PNG_SIGNATURE, PngHeader, png_size};
