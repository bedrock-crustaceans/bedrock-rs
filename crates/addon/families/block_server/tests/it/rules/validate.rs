//! `Block::validate` on a block built by hand: what loading would report.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::molang::MolangVersion;
use bedrock_addon_core::molang::RawVersion;
use bedrock_addon_family_block_server::Block;
use bedrock_addon_family_block_server::Permutation;

#[allow(unused_imports)]
use crate::common::*;

/// A condition built from a string is read at Molang version 13.
#[test]
fn the_constructors_build_a_valid_block() {
    let ruby = ruby_lamp();
    assert_eq!(
        ruby.permutations[0]
            .condition
            .source()
            .and_then(bedrock_addon_core::molang::MolangSource::raw_version),
        Some(RawVersion::from(MolangVersion::V13))
    );
}

/// The block built with the constructors validates without an error, with its two
/// permutations of the state.
#[test]
fn a_block_built_with_the_constructors_validates_without_an_error() {
    let ruby = ruby_lamp();
    assert!(
        errors(&ruby.validate(&context())).is_empty(),
        "{:#?}",
        ruby.validate(&context())
    );
    assert_eq!(ruby.permutation_count(), 2);
}

/// A broken one reports what loading would.
#[test]
fn validate_reports_what_loading_would() {
    let mut broken = Block::new(BlockId::parse("minecraft:ruby"));
    broken
        .permutations
        .push(Permutation::new(Molang::Const(1.0)));
    let d = broken.validate(&context());
    assert!(has_at(
        &d,
        |c| matches!(c.id(), "block_server/namespace"),
        Severity::Error,
        "description/identifier"
    ));
}
