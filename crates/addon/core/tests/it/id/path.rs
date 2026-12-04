//! Path identifiers: compared with their separators normalised, under the pack path rules.

use bedrock_addon_core::id::{IdError, LootTablePath, TexturePath};

use super::common::assert_same_key;

#[test]
fn a_path_compares_as_written() {
    let a = TexturePath::new("textures/blocks/stone").unwrap();
    assert_eq!(a.as_str(), "textures/blocks/stone");
    assert_eq!(a.path(), "textures/blocks/stone");
    assert_eq!(a.namespace(), None);
    assert!(!a.is_vanilla());
    assert_ne!(a, TexturePath::new("textures/blocks/Stone").unwrap());
    assert_same_key(&a, &TexturePath::new("textures/blocks/stone").unwrap());
}

/// A path compares as `PackPath` normalises it (`\` and repeated separators).
#[test]
fn a_path_compares_with_its_separators_normalised() {
    let slash = TexturePath::new("textures/blocks/stone").unwrap();
    let backslash = TexturePath::new("textures\\blocks\\stone").unwrap();
    let doubled = TexturePath::new("/textures//blocks/stone/").unwrap();
    assert_same_key(&slash, &backslash);
    assert_same_key(&slash, &doubled);
    assert_eq!(
        backslash.as_str(),
        "textures\\blocks\\stone",
        "as_str keeps what was written"
    );
    assert_ne!(slash, TexturePath::new("textures/blocksstone").unwrap());
    assert_ne!(slash, TexturePath::new("textures/blocks/stone/x").unwrap());
}

#[test]
fn a_loot_table_path_keeps_its_extension() {
    let path = LootTablePath::new("loot_tables/chests/simple_dungeon.json").unwrap();
    assert_eq!(path.as_str(), "loot_tables/chests/simple_dungeon.json");
}

#[test]
fn a_dot_segment_is_rejected() {
    assert!(matches!(
        TexturePath::new("textures/../secret"),
        Err(IdError::InvalidChar { index: 9, ch: '.' })
    ));
    assert!(matches!(
        TexturePath::new("./textures/stone"),
        Err(IdError::InvalidChar { index: 0, ch: '.' })
    ));
}

#[test]
fn a_path_longer_than_the_pack_path_limit_is_too_long() {
    let long = format!("textures/{}", "a".repeat(1100));
    assert!(matches!(TexturePath::new(long), Err(IdError::TooLong)));
}

#[test]
fn a_control_character_in_a_path_is_rejected() {
    assert!(matches!(
        TexturePath::new("textures/a\u{0}b"),
        Err(IdError::InvalidChar {
            index: 10,
            ch: '\0'
        })
    ));
}
