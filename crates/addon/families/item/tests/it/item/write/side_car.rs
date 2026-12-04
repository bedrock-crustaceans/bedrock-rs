//! The side-car of an item, which the newest format does not write: our keys
//! `custom_components_v1` and `legacy_on_dig_trigger`.

use crate::item::common::*;

/// The newest writer leaves the side-car list out, while the keyed entries made from it spell
/// it out again.
#[test]
fn the_newest_writer_leaves_the_custom_component_side_car_out() {
    let written = listed_custom_component().to_json().unwrap();
    assert!(!written.contains("\"custom_components_v1\""), "{written}");
}

/// The 1.26.50 format binds neither the side-car nor the digger's trigger, and the 1.26.0 root
/// binds the side-car as a deprecated name the game refuses: the item has no text that reads
/// back, and is refused at the side-car.
#[test]
fn a_triggered_digger_is_refused_by_the_writer_at_the_side_car() {
    match triggered_digger().to_json() {
        Err(bedrock_addon_json::EncodeError::NotRepresentable { at, .. }) => {
            assert_eq!(at.to_string(), "minecraft:item/__deprecated_components");
        }
        other => panic!("{other:?}"),
    }
}
