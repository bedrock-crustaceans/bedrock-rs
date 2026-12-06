//! A string enum: its names, its `ALL` and the lookups by name.

use bedrock_addon_core::schema::{Schema, UnknownName};

use super::EquipmentSlot;

#[test]
fn a_string_enum_names_its_values_through_rename_all() {
    assert_eq!(EquipmentSlot::ALL.len(), 5);
    assert_eq!(
        EquipmentSlot::NAMES,
        ["head", "chest", "legs", "feet", "main_hand"]
    );
    assert_eq!(EquipmentSlot::MainHand.name(), "main_hand");
    assert_eq!(EquipmentSlot::MainHand.to_string(), "main_hand");
}

#[test]
fn from_name_takes_a_name_as_spelt() {
    assert_eq!(EquipmentSlot::from_name("feet"), Some(EquipmentSlot::Feet));
    assert_eq!(EquipmentSlot::from_name("Feet"), None);
}

#[test]
fn parse_name_refuses_an_unknown_name_naming_what_the_enum_takes() {
    assert_eq!(
        EquipmentSlot::parse_name("tail"),
        Err(UnknownName {
            expected: "one of: head, chest, legs, feet, main_hand",
            found: "tail".to_owned(),
        })
    );
}

/// Block's horizontal direction: the game's order is not the declaration's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Schema)]
#[schema(rename_all = "snake_case", order = "game")]
#[repr(u8)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    /// The four directions, in the game's order.
    pub const ALL: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];
}

#[test]
fn a_string_enum_in_the_games_order_keeps_its_own_all() {
    assert_eq!(
        Direction::ALL,
        [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West
        ]
    );
    assert_eq!(Direction::NAMES, ["north", "south", "east", "west"]);
    assert_eq!(Direction::parse_name("east"), Ok(Direction::East));
    assert_eq!(Direction::West.to_string(), "west");
}
