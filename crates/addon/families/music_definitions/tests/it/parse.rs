//! Reading `sounds/music_definitions.json`: what a definition's name says of it.

use bedrock_addon_family_music_definitions::MusicCategory;

/// The categories the game gives the names it knows; any other name, or another case, has none.
const CATEGORIES: [(&str, Option<MusicCategory>); 10] = [
    ("menu", Some(MusicCategory::Menu)),
    ("game", Some(MusicCategory::Overworld)),
    ("creative", Some(MusicCategory::Overworld)),
    ("water", Some(MusicCategory::Overworld)),
    ("nether", Some(MusicCategory::Nether)),
    ("end", Some(MusicCategory::End)),
    ("endboss", Some(MusicCategory::Endboss)),
    ("credits", Some(MusicCategory::Credits)),
    ("bamboo_jungle", None),
    ("Menu", None),
];

#[test]
fn categories_come_from_the_name() {
    for (name, category) in CATEGORIES {
        assert_eq!(MusicCategory::from_name(name), category, "{name}");
    }
}

#[test]
fn the_categories_are_numbered_as_the_game_numbers_them() {
    let numbers: Vec<u8> = CATEGORIES[..8]
        .iter()
        .map(|(_, category)| category.unwrap() as u8)
        .collect();
    assert_eq!(numbers, [0, 1, 1, 1, 2, 3, 4, 5]);
}
