//! The glint's chain by `version_chain!`: a family without a beta struct.

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::{Loaded, load, write_payload};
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

/// The newest struct a family without a beta struct loads is written through its chain's writer.
#[test]
fn the_newest_struct_of_a_family_without_a_beta_struct_writes_through_its_chain() {
    let Loaded::Stable(glint) = loaded_glint() else {
        unreachable!("no beta struct")
    };
    assert_eq!(
        written_latest::<by_macro::GlintChain>(&glint),
        write_payload(&spark()).unwrap()
    );
}
