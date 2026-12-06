//! Behavior tests for `ContentProvider::is_air` / `VanillaContent`'s implementation of it.

use bedrock_level::provider::ContentProvider;
use bedrock_level::subchunk::PaletteEntry;
use bedrock_vanilla_data::VanillaContent;

#[test]
fn vanilla_content_classifies_modern_air_by_name() {
    let provider = VanillaContent;
    let air = bedrock_level::subchunk::BlockDef {
        name: "minecraft:air".to_string(),
        version: None,
        states: indexmap::IndexMap::default(),
    };
    let stone = bedrock_level::subchunk::BlockDef {
        name: "minecraft:stone".to_string(),
        version: None,
        states: indexmap::IndexMap::default(),
    };

    assert_eq!(
        provider.is_air(&PaletteEntry::Modern(air)),
        Some(true),
        "minecraft:air is the fixed vanilla air block name at every pinned generated tag \
         at every pinned tag"
    );
    assert_eq!(provider.is_air(&PaletteEntry::Modern(stone)), Some(false));
}

#[test]
fn vanilla_content_declines_to_classify_legacy_and_numeric_entries() {
    let provider = VanillaContent;

    assert_eq!(
        provider.is_air(&PaletteEntry::Legacy {
            name: "minecraft:air".to_string(),
            val: 0,
        }),
        None,
        "the legacy table has no second source to check an air-name/val guess against \
         so this arm honestly reports \"cannot classify\""
    );
    assert_eq!(
        provider.is_air(&PaletteEntry::Numeric { id: 0, data: 0 }),
        None
    );
}
