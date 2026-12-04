//! An item built in memory: where it is written and what it is written as.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_family_item::component::{Glint, MaxStackSize};
use bedrock_addon_family_item::{Item, ItemFormat};

use super::super::common::*;

/// A new item with a stack size and a glint.
fn ruby() -> Item {
    let mut item = Item::new(ItemId::new("demo:ruby").unwrap());
    item.components.insert(MaxStackSize::new(16));
    item.components.insert(Glint::new(true));
    item
}

#[test]
fn a_new_item_is_placed_by_its_identifier() {
    assert_eq!(ruby().default_path().as_str(), "items/demo/ruby.json");
}

#[test]
fn a_new_item_reads_back_with_its_components_and_description() {
    let item = ruby();
    let back = loaded_value(&item.to_json().unwrap());
    assert_eq!(back.components, item.components);
    assert_eq!(back.description, item.description);
}

/// A new item has no component, and a document without one is the legacy item format to the
/// game at every version: the item is written as that document, the one the game's own
/// `honeycomb.json` is, built in memory and read from a file: one text.
#[test]
fn a_new_item_without_a_component_is_written_as_the_legacy_document_it_is() {
    let new = Item::new(ItemId::parse("demo:honeycomb"));
    let written = new.to_json().expect("a new item is written");
    let read = loads(
        r#"{"format_version": "1.16", "minecraft:item": {"description": {"identifier": "demo:honeycomb"}}}"#,
        &third_party(),
    );
    assert_eq!(read.legacy.format, ItemFormat::Legacy);
    assert_eq!(read.to_json().ok().as_ref(), Some(&written));
    let mut by_hand = Item::new(ItemId::parse("demo:honeycomb"));
    by_hand.legacy.format = ItemFormat::Legacy;
    by_hand.legacy.format_item = Some(bedrock_addon_family_item::LegacyFormatItem::default());
    assert_eq!(by_hand.to_json().ok().as_ref(), Some(&written));
}

/// The text of a new item without a component reads back as the legacy item the game makes of
/// it, with no finding but the note of the format, and is written as itself.
#[test]
fn a_new_item_without_a_component_reads_back_as_a_legacy_item() {
    let new = Item::new(ItemId::parse("demo:honeycomb"));
    let written = new.to_json().expect("a new item is written");
    let again = loads(&written, &third_party());
    assert_eq!(again.legacy.format, ItemFormat::Legacy);
    assert_eq!(again.description.identifier, new.description.identifier);
    assert_eq!(again.components.iter().count(), 0);
    assert!(
        again
            .diagnostics()
            .iter()
            .all(|f| f.code.id() == "core/legacy_item_format"),
        "{:?}",
        again.diagnostics()
    );
    assert_eq!(again.to_json().ok(), Some(written));
}
