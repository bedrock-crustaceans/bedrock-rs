//! A folder behaviour pack with one block without permutations, and its resource pack
//! (manifest only), load through `Pack::from_files` and `PackStack::of`; the block resolves.

use bedrock_addon::document::Resolution;
use bedrock_addon::id::BlockId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackStack, Resource};

use super::common::{manifest, pack};

/// The block: base components only.
const RUBY: &str = r#"{
  "format_version": "1.26.20",
  "minecraft:block": {
    "description": {
      "identifier": "demo:ruby_block",
      "menu_category": { "category": "construction", "group": "minecraft:itemGroup.name.ore" }
    },
    "components": {
      "minecraft:destructible_by_mining": { "seconds_to_destroy": 3 },
      "minecraft:friction": 0.4,
      "minecraft:light_emission": 4
    }
  }
}"#;

/// The behaviour pack and its resource pack.
fn stacks() -> (PackStack<Behavior>, PackStack<Resource>) {
    let bp = pack(vec![
        ("manifest.json", manifest(1, "data", "ruby bp").into_bytes()),
        ("blocks/ruby.json", RUBY.as_bytes().to_vec()),
    ]);
    let rp = pack(vec![(
        "manifest.json",
        manifest(2, "resources", "ruby rp").into_bytes(),
    )]);
    let behavior =
        PackStack::<Behavior>::of([bp], LoadOptions::default()).expect("a behaviour pack");
    let resource =
        PackStack::<Resource>::of([rp], LoadOptions::default()).expect("a resource pack");
    (behavior, resource)
}

#[test]
fn the_folder_packs_load_and_the_block_is_defined() {
    let (bp, rp) = stacks();
    assert_eq!(rp.packs().len(), 1, "the resource pack is on its stack");
    let id = BlockId::from_static("demo:ruby_block");
    let blocks = bp.blocks_server();
    assert!(blocks.rejected().is_empty(), "{:#?}", blocks.rejected());
    let Resolution::Defined(block) = blocks.resolve(&id) else {
        panic!("demo:ruby_block is not defined: {blocks:#?}");
    };
    assert_eq!(block.origin().path.as_str(), "blocks/ruby.json");
    assert!(block.permutations.is_empty());
    assert!(
        blocks
            .diagnostics()
            .all(|d| d.severity < bedrock_addon::diagnostic::Severity::Warning),
        "{:#?}",
        blocks.diagnostics().collect::<Vec<_>>()
    );
}

/// A beta block (admitted by Beta APIs in a user pack).
const BETA_BLOCK: &str = r#"{
  "format_version": "beta",
  "minecraft:block": {
    "description": { "identifier": "demo:ladder" },
    "components": { "minecraft:friction": 0.4 }
  }
}"#;

/// With Beta APIs a beta block goes to the registry's beta side, not the stable one; without
/// them the file is refused.
#[test]
fn a_beta_block_goes_to_the_beta_registry_with_beta_apis() {
    let id = BlockId::from_static("demo:ladder");
    let stack = |beta_apis: bool| {
        let bp = pack(vec![
            ("manifest.json", manifest(1, "data", "beta bp").into_bytes()),
            ("blocks/ladder.json", BETA_BLOCK.as_bytes().to_vec()),
        ]);
        PackStack::<Behavior>::of(
            [bp],
            LoadOptions {
                beta_apis,
                ..LoadOptions::default()
            },
        )
        .expect("a behaviour pack")
    };
    let with = stack(true);
    let blocks = with.blocks_server();
    assert!(blocks.rejected().is_empty(), "{:#?}", blocks.rejected());
    let beta = blocks.beta().expect("a beta registry with Beta APIs");
    assert!(beta.contains(&id));
    assert!(!blocks.contains(&id));
    let without = stack(false);
    assert_eq!(without.blocks_server().rejected().len(), 1);
}
