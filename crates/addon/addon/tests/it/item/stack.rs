//! `bp.items()`: the accessor walks `items/` of every pack bottom-up and the top pack's
//! definition wins.

use bedrock_addon::id::ItemId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackStack};

use super::pack_common::bp;

const LOW: &[u8] = br#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "demo:ruby"}, "components": {"minecraft:max_stack_size": 8}}}"#;
const HIGH: &[u8] = br#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "demo:ruby"}, "components": {"minecraft:max_stack_size": 16}}}"#;
const OTHER: &[u8] = br#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:old"}, "components": {"minecraft:max_stack_size": 4}}}"#;
const BROKEN: &[u8] = br#"{"format_version": "1.26.30", "minecraft:item": {"description": {}}}"#;

/// A stack of two packs: the top one defines `demo:ruby`; the bottom one defines it too, and
/// holds an item in a sub-folder, a broken item and a file that is no JSON.
fn two_packs() -> PackStack<Behavior> {
    let top = bp(1).file("items/ruby.json", HIGH).open();
    let bottom = bp(2)
        .file("items/ruby.json", LOW)
        .file("items/sub/old.json", OTHER)
        .file("items/broken.json", BROKEN)
        .file("items/readme.txt", b"not an item")
        .open();
    PackStack::<Behavior>::of([top, bottom], LoadOptions::default()).unwrap()
}

/// The JSON files of `items/` and its sub-folders are read; the file that is no JSON is not.
#[test]
fn every_items_file_is_read() {
    let stack = two_packs();
    let items = stack.items();
    assert_eq!(items.len(), 2);
    assert!(items.contains(&ItemId::new("demo:old").unwrap()));
}

#[test]
fn a_broken_item_is_rejected() {
    let stack = two_packs();
    assert_eq!(stack.items().rejected().len(), 1);
}

/// A legacy seed whose `crop_result` names no block loads: the game's line for it does not
/// reject the item. The link pass tells of the crop (`tests/it/link/content`).
#[test]
fn a_seed_with_an_unknown_crop_loads() {
    const BAD: &[u8] = br#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:bad_seeds"}, "components": {"minecraft:seed": {"crop_result": "demo:not_a_block"}}}}"#;
    const BUILT_IN: &[u8] = br#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:wheat_seeds"}, "components": {"minecraft:seed": {"crop_result": "wheat"}}}}"#;
    const CUSTOM: &[u8] = br#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:crop_seeds"}, "components": {"minecraft:seed": {"crop_result": "demo:crop"}}}}"#;
    const CROP: &[u8] = br#"{"format_version": "1.21.0", "minecraft:block": {"description": {"identifier": "demo:crop"}, "components": {}}}"#;
    let pack = bp(1)
        .file("items/bad_seeds.json", BAD)
        .file("items/wheat_seeds.json", BUILT_IN)
        .file("items/crop_seeds.json", CUSTOM)
        .file("blocks/crop.json", CROP)
        .open();
    let stack = PackStack::<Behavior>::of([pack], LoadOptions::default()).unwrap();
    assert_eq!(stack.items().len(), 3);
}

/// With Beta APIs a beta item goes to the registry's beta side, not the stable one; without
/// them the file is refused.
#[test]
fn a_beta_item_goes_to_the_beta_registry_with_beta_apis() {
    const BETA: &[u8] = br#"{"format_version": "beta", "minecraft:item": {"description": {"identifier": "demo:ruby"}, "components": {"minecraft:max_stack_size": 8}}}"#;
    let id = ItemId::new("demo:ruby").unwrap();
    let stack = |beta_apis: bool| {
        let pack = bp(1).file("items/ruby.json", BETA).open();
        PackStack::<Behavior>::of(
            [pack],
            LoadOptions {
                beta_apis,
                ..LoadOptions::default()
            },
        )
        .unwrap()
    };
    let with = stack(true);
    let items = with.items();
    assert!(items.rejected().is_empty(), "{:#?}", items.rejected());
    let beta = items.beta().expect("a beta registry with Beta APIs");
    assert!(beta.contains(&id));
    assert!(!items.contains(&id));
    assert_eq!(stack(false).items().rejected().len(), 1);
}
