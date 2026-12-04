//! Writing `biomes_client.json` back: the key a bare biome key is written under, round trips,
//! and the file's path.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_family_biome_client_legacy::BiomesClientLegacy;

use super::common::{BARE_KEY, context, path, vanilla};

/// A key of `biomes` written without a namespace is written back as `minecraft:<key>`: it is
/// what the game makes of the key before it reads anything else of the file, so the written
/// file is the same file to the game.
#[test]
fn a_bare_biome_key_is_written_with_the_namespace_the_game_gives_it() {
    let read = BiomesClientLegacy::parse(&path(), BARE_KEY.as_bytes(), &context()).unwrap();
    let written = read.to_json().unwrap();
    assert!(written.contains(r#""minecraft:plains""#), "{written}");
    assert!(!written.contains(r#""plains""#), "{written}");
    assert!(written.contains(r#""default""#) && written.contains(r#""demo:marsh""#));
}

/// The written file reads back as the value the file gave, says what it said, and is written as
/// itself.
#[test]
fn a_file_with_a_bare_key_reads_back_as_written() {
    let read = BiomesClientLegacy::parse(&path(), BARE_KEY.as_bytes(), &context()).unwrap();
    let written = read.to_json().unwrap();
    let again = BiomesClientLegacy::parse(&path(), written.as_bytes(), &context()).unwrap();
    assert_eq!(again.value(), read.value());
    assert_eq!(
        format!("{:?}", again.diagnostics()),
        format!("{:?}", read.diagnostics())
    );
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn vanilla_s_file_reads_back_as_written() {
    let alone = BiomesClientLegacy::parse(&path(), vanilla().as_bytes(), &context()).unwrap();
    let again = BiomesClientLegacy::parse(&path(), alone.to_json().unwrap().as_bytes(), &context());
    assert_eq!(again.unwrap().value(), alone.value());
}

#[test]
fn the_file_is_placed_at_biomes_client_json() {
    let alone = BiomesClientLegacy::parse(&path(), vanilla().as_bytes(), &context()).unwrap();
    assert_eq!(alone.default_path().as_str(), "biomes_client.json");
}
