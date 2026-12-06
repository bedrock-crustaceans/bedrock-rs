//! Why this crate does not add a `LevelChunkMetaDataDictionary` entry when a chunk lands in a
//! dimension the dictionary has none for: the 8-byte `DictionaryKey` the game would assign
//! cannot be derived, so any key invented here would be a fabrication.
//!
//! `dictionary_key_candidates_match_no_real_entry` tries to derive every real key (23 entries
//! across the four dictionary-bearing worlds) from the entry's own stored NBT bytes (with and
//! without the trailing `TAG_End`), from a canonical field subset (`DimensionName` plus the
//! height-range bounds) and from `DimensionName` alone, with FNV-1a 64, xxHash64 (seed 0),
//! `MurmurHash64A` (seed 0), CRC-64/XZ, SipHash-1-3 and SipHash-2-4 (zero key) and plain
//! truncation to the first 8 bytes, each little- and big-endian: no candidate matches a single
//! key. The 23 keys show no counter-like or seed-like pattern (no shared prefix, no small or
//! sequential values, no run of zero bytes).
//!
//! Three real keys repeat, each pair spanning `v1_18_30` and `v1_19_30` with identical entry
//! bytes. Both fixtures come from one upstream test world saved across two version exports, so
//! the repeat is as well explained by "the entry was carried forward, key included" as by "the
//! key is a function of the content"; the corpus cannot tell the two apart.
//!
//! A chunk only ever carries a `0x3f` record for a dimension the dictionary has an entry for.
//! Real Nether chunks exist in `v1_19_30` (1) and `v1_20_81` (308), and real End chunks in
//! `v1_18_30` (1), `v1_19_30` (1) and `v1_20_81` (37), with no `Nether`/`TheEnd` dictionary
//! entry in those worlds, and every one of those chunks has no `0x3f` record at all, not a
//! dangling one (`chunks_in_a_dimension_without_a_dictionary_entry_carry_no_0x3f_record`).
//! `1_26_seed` is the one world with a `TheEnd` entry, and there every one of its 26 End chunks
//! carries a resolving `0x3f` (`records::metadata_dictionary::read`). A `0x3f` pointing at
//! nothing is a state this crate could only create itself, by keeping a `0x3f` value read under
//! one dimension while writing the chunk into another.

use crate::common as support;

use bedrock_level::key::{Key, KeyVariant};
use bedrock_shared::world::dimension::Dimension;

/// Every dictionary-bearing world only ever gives a chunk a `0x3f` record
/// for a dimension the dictionary actually names -- a chunk in a dimension
/// with no entry simply carries no `0x3f` at all, never a dangling one.
#[test]
fn chunks_in_a_dimension_without_a_dictionary_entry_carry_no_0x3f_record() {
    use std::io::Cursor;

    // (world, dimensions the dictionary names) -> every other dimension
    // with real chunks in that world must show zero 0x3f records.
    let dictionary_named_dimensions = std::collections::HashMap::from([
        ("v1_18_30", vec![Dimension::Overworld]),
        ("v1_19_30", vec![Dimension::Overworld]),
        ("v1_20_81", vec![Dimension::Overworld]),
        ("1_26_seed", vec![Dimension::Overworld, Dimension::End]),
    ]);

    let mut checked_worlds = 0;
    for (name, _tmp, db) in support::open_all_worlds() {
        let Some(named) = dictionary_named_dimensions.get(name.as_str()) else {
            continue;
        };

        let mut chunks_without_entry_that_have_0x3f: Vec<(Dimension, i32, i32)> = Vec::new();
        let mut saw_a_chunk_outside_named_dimensions = false;
        let mut keys = db.keys().unwrap();
        for kv in &mut keys {
            let key_bytes = kv.key();
            let mut cursor = Cursor::new(key_bytes.as_ref());
            let Ok(key) = Key::deserialize(&mut cursor) else {
                continue;
            };
            if named.contains(&key.dimension) {
                continue;
            }
            saw_a_chunk_outside_named_dimensions = true;
            if key.data == KeyVariant::MetadataDictionaryKey {
                chunks_without_entry_that_have_0x3f.push((key.dimension, key.chunk.0, key.chunk.1));
            }
        }

        assert!(
            chunks_without_entry_that_have_0x3f.is_empty(),
            "{name}: found 0x3f records for a dimension the dictionary has no entry for: {chunks_without_entry_that_have_0x3f:?}"
        );
        if saw_a_chunk_outside_named_dimensions {
            checked_worlds += 1;
        }
    }
    // Three of the four worlds (v1_18_30, v1_19_30, v1_20_81) have a real
    // Nether and/or End chunk despite no matching dictionary entry --
    // that's the corpus fact this test is built on. 1_26_seed has no
    // Nether chunks at all, so it never exercises this path even though it
    // is still scanned above (for the dangling-0x3f assertion).
    assert_eq!(
        checked_worlds, 3,
        "expected exactly three worlds to have a chunk outside its dictionary's named dimensions"
    );
}
