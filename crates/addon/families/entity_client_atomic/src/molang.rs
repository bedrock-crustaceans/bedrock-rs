//! The Molang an atomic client entity compiles when it loads: the statements of `initialize`
//! and `pre_animation`. The game compiles each string with no queries (an entity is not there
//! to ask) and nothing random; assignments are what these two lists are for. A rejected
//! statement drops the file.
//!
//! The `blend_weight` and `condition` of an `animate` entry are not compiled here: the game
//! compiles them later, in the client entity it converts the document into.

use bedrock_addon_core::molang::{MolangFieldSpec, OpsRule, ReaderKind};

/// A statement of `initialize` or `pre_animation`: compiled at the pack's version with no
/// query, assignments allowed and nothing random, an empty text included; a rejection drops
/// the document.
pub(crate) const SCRIPT: MolangFieldSpec = MolangFieldSpec::REJECTING
    .reader(ReaderKind::StrictVersioned)
    .only(&[])
    .ops(OpsRule::NoRandom)
    .compile_empty();
