//! The game's own attachables, read as the game reads them. The files under
//! `tests/fixtures/vanilla/` are copied from the game's sample resource pack (1.26.50),
//! `resource_pack/attachables/`.

use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_attachable::Condition;
use bedrock_addon_shared_visual::HeldItemScale;

use crate::common::*;

/// The text of a binding's Molang condition.
fn condition_text(condition: &Condition) -> &str {
    match condition {
        Condition::Molang(source) => source.as_str(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn vanilla_s_diamond_helmet_loads_clean_without_an_item_binding() {
    let text = fixture("vanilla/diamond_helmet.json");
    let document = loaded(attachable(&text, &cx()));
    clean(document.diagnostics());
    assert_eq!(document.identifier().as_str(), "minecraft:diamond_helmet");
    // No `item`: the attachable is drawn for the item of its own identifier.
    assert_eq!(document.description.own.item, None);
    assert_eq!(document.binding(), None);
    assert!(document.bound_items().is_empty());
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert!(scripts.parent_setup.is_some());
}

#[test]
fn vanilla_s_player_override_binds_its_item_under_a_player_condition() {
    let text = fixture("vanilla/diamond_helmet.player.json");
    let document = loaded(attachable(&text, &cx()));
    clean(document.diagnostics());
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 10, 0));
    assert_eq!(
        document.identifier().as_str(),
        "minecraft:diamond_helmet.player"
    );
    let (item, condition) = document.binding().unwrap();
    assert_eq!(item.as_str(), "minecraft:diamond_helmet");
    assert_eq!(
        condition_text(&condition),
        "query.owner_identifier == 'minecraft:player'"
    );
    assert!(!condition.is_always() && !condition.is_never());
}

#[test]
fn the_newest_shape_reads_its_scale_scripts_and_binding() {
    let text = fixture("wand_at_1_26_0.json");
    let document = loaded(attachable(&text, &cx()));
    clean(document.diagnostics());
    assert_eq!(document.held_item_scale(), 0.5);
    assert_eq!(
        document.description.slots.held_item_scale,
        Some(HeldItemScale::Number(0.5))
    );
    assert_eq!(
        document.initialize().as_deref(),
        Some("variable.charge = 0;variable.glow = 1;")
    );
    let (item, condition) = document.binding().unwrap();
    assert_eq!(item.as_str(), "example:wand");
    assert!(condition.is_always());
}
