//! The glint's chain by `version_chain!`: a family without a beta struct.

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::{Loaded, load};
use bedrock_addon_json::JsonSlice;

use super::common::*;

/// The glint loaded by its chain.
fn loaded_glint() -> Loaded<by_macro::GlintChain> {
    let outcome = load::<by_macro::GlintChain>(JsonSlice::new(GLINT), &LoadContext::detached());
    let Some(loaded) = outcome.value else {
        panic!("rejected: {:?}", outcome.diagnostics)
    };
    loaded
}

#[test]
fn a_family_without_a_beta_struct_loads_a_stable_value_that_clones() {
    assert_eq!(loaded_glint().clone(), Loaded::Stable(spark()));
}
