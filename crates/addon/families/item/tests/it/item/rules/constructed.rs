//! The validation of an item built in memory (`Item::validate`).

use bedrock_addon_core::id::ItemId;
use bedrock_addon_family_item::Item;
use bedrock_addon_family_item::component::{Glint, MaxStackSize};

use super::super::common::*;

#[test]
fn a_new_item_with_a_stack_size_and_a_glint_is_valid() {
    let mut item = Item::new(ItemId::new("demo:ruby").unwrap());
    item.components.insert(MaxStackSize::new(16));
    item.components.insert(Glint::new(true));
    assert!(
        item.validate(&third_party()).is_empty(),
        "{:#?}",
        item.validate(&third_party())
    );
}

#[test]
fn a_constructed_storage_item_needs_a_stack_size_of_one() {
    // the newest format is past every release: a third-party pack may use any component, but
    // the validators still run
    let mut item = Item::new(ItemId::new("demo:pouch").unwrap());
    item.components
        .insert(bedrock_addon_family_item::component::StorageItem::default());
    let d = item.validate(&third_party());
    let errors: Vec<(&str, String)> = d
        .iter()
        .filter(|f| f.severity == bedrock_addon_core::diagnostic::Severity::Error)
        .map(|f| (f.code.id(), f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        errors,
        [(
            "item/storage_needs_stack_of_one",
            "minecraft:item/components/minecraft:storage_item".to_owned()
        )],
        "{d:#?}"
    );
}
