//! Reading `biomes_client.json` on its own into the typed value, and looking an entry up.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::BiomeId;
use bedrock_addon_family_biome_client_legacy::{BiomeClientLegacy, BiomesClientLegacy};

use super::common::{BARE_KEY, context, path};

const PLAINS: &str = "minecraft:plains";

/// An entry is found under the biome's full name, else, for a `minecraft`
/// biome, under its bare name.
#[test]
fn the_lookup_falls_back_to_the_bare_name() {
    let mut value = BiomesClientLegacy::default();
    value
        .biomes
        .insert(BiomeId::parse("plains"), BiomeClientLegacy::default());
    assert!(value.get(&BiomeId::from_static(PLAINS)).is_some());
    assert!(value.get(&BiomeId::parse("myns:plains")).is_none());
    assert!(value.get(&BiomeId::parse("minecraft:desert")).is_none());
}

/// A key of `biomes` written without a namespace is read as `minecraft:<key>`, as the game's
/// pre-merge transform renames every bare key but `default`; the renamed key follows the
/// others, as the game walks the keys of an object by name.
#[test]
fn a_bare_key_is_read_under_the_namespace_the_game_gives_it() {
    let read = BiomesClientLegacy::parse(&path(), BARE_KEY.as_bytes(), &context()).unwrap();
    let keys: Vec<&str> = read
        .biomes
        .keys()
        .map(bedrock_addon_core::id::Id::as_str)
        .collect();
    assert_eq!(keys, ["demo:marsh", "minecraft:plains"]);
}

#[test]
fn a_file_that_is_no_json_is_refused() {
    let refused = BiomesClientLegacy::parse(&path(), b"{", &context()).expect_err("refused");
    let syntax: Vec<_> = refused
        .diagnostics
        .iter()
        .filter(|d| d.code.id() == "core/syntax")
        .collect();
    assert_eq!(syntax.len(), 1, "{:#?}", refused.diagnostics);
}
