//! A component-based item whose every component the load drops holds none, and a text whose
//! `components` name no registered component is the legacy item format to the game
//! (`isComponentBasedItemSchema`): the document that was read has no text. The load says so at
//! `components`, and the writer refuses it there.

use bedrock_addon_core::document::Document;
use bedrock_addon_family_item::{Item, ItemFormat};
use bedrock_addon_json::EncodeError;

use crate::item::common::*;

/// A 1.21.10 item of `components`.
fn item_of(components: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.10", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}}}"#
    )
}

/// The findings of `document` at `components`, as `code severity` lines.
fn told_at_components(document: &Document<Item>) -> Vec<String> {
    document
        .diagnostics()
        .iter()
        .filter(|f| f.location.json_path.to_string() == "minecraft:item/components")
        .map(|f| format!("{} {:?}", f.code.id(), f.severity))
        .collect()
}

/// An item whose one component is dropped (an empty `absorbable_causes`, a check of ours whose
/// binding was not read: an information): component-based, and empty.
fn every_component_dropped() -> Document<Item> {
    loads(
        &item_of(r#""minecraft:damage_absorption": {"absorbable_causes": []}"#),
        &third_party(),
    )
}

/// The load's note of ours, an information.
#[test]
fn an_item_whose_every_component_the_load_drops_is_told_at_its_components() {
    let lone = every_component_dropped();
    assert_eq!(lone.legacy.format, ItemFormat::DataDriven);
    assert_eq!(lone.components.iter().count(), 0);
    assert_eq!(told_at_components(&lone), ["core/invalid_value Info"]);
}

#[test]
fn an_item_whose_every_component_the_load_drops_is_refused_by_the_writer_at_its_components() {
    match every_component_dropped().to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => {
            assert_eq!(at.to_string(), "minecraft:item/components");
        }
        other => panic!("{other:?}"),
    }
}

/// A second component that is kept: nothing to tell, written, and read back as it is.
#[test]
fn an_item_that_keeps_a_component_beside_a_dropped_one_is_written_and_reads_back() {
    let cx = third_party();
    let kept = loads(
        &item_of(
            r#""minecraft:damage_absorption": {"absorbable_causes": []}, "minecraft:max_stack_size": 16"#,
        ),
        &cx,
    );
    assert_eq!(told_at_components(&kept), Vec::<String>::new());
    let written = kept.to_json().expect("an item with a component is written");
    let again = loads(&written, &cx);
    assert_eq!(again.legacy.format, ItemFormat::DataDriven);
    assert_eq!(again.to_json().ok(), Some(written));
}
