//! `LevelChunkMetaDataDictionary` against every fixture world plus the 1.26 seed world
//! (`tests/fixtures/level.tar.gz`): which worlds carry the key and with how many entries, a
//! byte-identical decode/encode round trip of every real dictionary, the link from every chunk's
//! `0x3f` record into its dictionary, and the typed accessors on real entries.

use crate::common as support;

use std::collections::HashMap;
use std::io::Cursor;

use bedrock_level::key::{Key, KeyVariant};
use bedrock_level::metadata_dictionary::{self, MetadataDictionary};

/// The exact set of worlds found to carry `LevelChunkMetaDataDictionary`,
/// with their entry counts. Established by a direct scan
/// (`db.get(metadata_dictionary::KEY)`) of the whole corpus: every other
/// world in `support::open_all_worlds()` -- `v1_12`, `v1_16`, both `v1_17_20` worlds, all
/// three `v1_17_40` worlds, and all three `v1_18` worlds -- has no such key
/// at all. Those are all pre-1.18.30 saves or `v1_18`'s own line, which
/// predates the dictionary; nothing here claims that boundary is exact,
/// only that it is what this corpus shows.
fn expected_counts() -> HashMap<&'static str, u32> {
    HashMap::from([
        ("v1_18_30", 3),
        ("v1_19_30", 7),
        ("v1_20_81", 3),
        ("1_26_seed", 10),
    ])
}

#[test]
fn every_real_dictionary_has_the_expected_entry_count() {
    let expected = expected_counts();
    let mut found: HashMap<String, u32> = HashMap::new();

    for (name, _tmp, db) in support::open_all_worlds() {
        if let Some(buf) = db.get(metadata_dictionary::KEY).unwrap() {
            let dict = MetadataDictionary::decode(&buf)
                .unwrap_or_else(|e| panic!("{name}: failed to decode dictionary: {e}"));
            found.insert(name, u32::try_from(dict.len()).unwrap());
        }
    }

    assert_eq!(
        found.len(),
        expected.len(),
        "expected exactly {:?} to carry the dictionary, found {:?}",
        expected.keys().collect::<Vec<_>>(),
        found.keys().collect::<Vec<_>>()
    );
    for (name, count) in &expected {
        assert_eq!(
            found.get(*name).copied(),
            Some(*count),
            "{name}: unexpected entry count"
        );
    }
}

#[test]
fn decode_then_encode_reproduces_every_real_dictionary_byte_for_byte() {
    for (name, _tmp, db) in support::open_all_worlds() {
        let Some(buf) = db.get(metadata_dictionary::KEY).unwrap() else {
            continue;
        };
        let original: &[u8] = &buf;
        let dict = MetadataDictionary::decode(original)
            .unwrap_or_else(|e| panic!("{name}: failed to decode dictionary: {e}"));
        let re_encoded = dict
            .encode()
            .unwrap_or_else(|e| panic!("{name}: failed to encode dictionary: {e}"));
        assert_eq!(
            re_encoded, original,
            "{name}: re-encoded dictionary is not byte-identical to the original"
        );
    }
}

/// For every world that carries a dictionary, every chunk's `0x3f`
/// `MetadataDictionaryKey` value resolves to one of the dictionary's entry keys.
/// This is the direct evidence that the 8-byte value under a chunk's
/// `0x3f` record is exactly a [`metadata_dictionary::DictionaryKey`], not
/// merely a same-length coincidence: across all four worlds, every single
/// `0x3f` record found resolves (230, 260, 246 and 308 of them), and none are left dangling.
#[test]
fn x3f_link_resolves_for_every_chunk_in_every_dictionary_world() {
    let expected_chunks = HashMap::from([
        ("v1_18_30", 230u64),
        ("v1_19_30", 260u64),
        ("v1_20_81", 246u64),
        ("1_26_seed", 308u64),
    ]);

    let mut checked_worlds = 0;
    for (name, _tmp, db) in support::open_all_worlds() {
        let Some(buf) = db.get(metadata_dictionary::KEY).unwrap() else {
            continue;
        };
        let dict = MetadataDictionary::decode(&buf).unwrap();

        let mut resolved = 0u64;
        let mut unresolved = Vec::new();
        let mut keys = db.keys().unwrap();
        for kv in &mut keys {
            let key_bytes = kv.key();
            let mut cursor = Cursor::new(key_bytes.as_ref());
            let Ok(key) = Key::deserialize(&mut cursor) else {
                continue;
            };
            if key.data != KeyVariant::MetadataDictionaryKey {
                continue;
            }

            let value = kv.value();
            let link: Option<metadata_dictionary::DictionaryKey> =
                <[u8; 8]>::try_from(value.as_ref()).ok();
            match link {
                Some(link) if dict.get(&link).is_some() => resolved += 1,
                _ => unresolved.push(key.chunk),
            }
        }

        assert!(
            unresolved.is_empty(),
            "{name}: {} chunk(s) had a 0x3f value that did not resolve: {:?}",
            unresolved.len(),
            unresolved
        );
        assert_eq!(
            Some(resolved),
            expected_chunks.get(name.as_str()).copied(),
            "{name}: unexpected resolved-chunk count"
        );
        checked_worlds += 1;
    }
    assert_eq!(checked_worlds, 4, "expected exactly four worlds to check");
}

/// The 1.26 seed world's dictionary, decoded.
fn seed_world_dictionary() -> MetadataDictionary {
    let (_tmp, db) = support::open_seed_world();
    let buf = db.get(metadata_dictionary::KEY).unwrap().unwrap();
    MetadataDictionary::decode(&buf).unwrap()
}

/// The 1.26 seed world's dictionary carries both `Overworld` and `TheEnd` entries, so
/// `dimension_name` reads a real field, not only the synthetic ones of
/// `src/metadata_dictionary.rs`'s unit tests.
#[test]
fn dimension_name_reads_overworld_and_the_end_from_the_1_26_seed_world() {
    let dict = seed_world_dictionary();
    let dimension_names: std::collections::HashSet<_> = dict
        .iter()
        .filter_map(|(_, entry)| entry.dimension_name())
        .collect();
    assert!(dimension_names.contains("Overworld"));
    assert!(dimension_names.contains("TheEnd"));
}

/// The 1.26 seed world's original height ranges are the extended Overworld's (-64..320) and
/// the End's (0..256).
#[test]
fn original_height_ranges_are_read_from_the_1_26_seed_world() {
    let dict = seed_world_dictionary();
    let mut saw_extended_overworld = false;
    let mut saw_end_range = false;
    for (_, entry) in &dict {
        match entry.dimension_name() {
            Some("Overworld") => {
                if let Some(range) = entry.original_dimension_height_range() {
                    assert_eq!(range.min, -64);
                    assert_eq!(range.max, 320);
                    saw_extended_overworld = true;
                }
            }
            Some("TheEnd") => {
                if let Some(range) = entry.original_dimension_height_range() {
                    assert_eq!(range.min, 0);
                    assert_eq!(range.max, 256);
                    saw_end_range = true;
                }
            }
            _ => {}
        }
    }
    assert!(saw_extended_overworld, "no Overworld height range found");
    assert!(saw_end_range, "no TheEnd height range found");
}

/// Some real entries lack `LastSavedDimensionHeightRange`/`LastSavedBaseGameVersion` entirely
/// (a chunk saved only once has nothing to distinguish "last saved" from "original"), so the
/// accessor returns `None` rather than erroring or panicking.
#[test]
fn an_entry_without_a_last_saved_height_range_reads_none() {
    let dict = seed_world_dictionary();
    assert!(
        dict.iter()
            .any(|(_, e)| e.last_saved_dimension_height_range().is_none()),
        "expected at least one real entry with no LastSavedDimensionHeightRange"
    );
}
