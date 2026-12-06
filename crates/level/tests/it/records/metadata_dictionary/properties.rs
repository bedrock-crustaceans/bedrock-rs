//! Round-trip and malformed-input property tests for `LevelChunkMetaDataDictionary`.

use crate::common as support;

use bedrock_level::metadata_dictionary::{
    DICTIONARY_KEY_LEN, MetadataDictionary, MetadataDictionaryEntry,
};
use proptest::prelude::*;
use support::nbt::nbt_leaf;

/// A small, bounded NBT compound value -- enough variety (`nbt_leaf()`'s
/// primitive-typed fields) to exercise the order-preserving round trip
/// without needing a full recursive NBT generator.
fn dictionary_entry_value() -> impl Strategy<Value = nbtx::Value> {
    let field_name = "[A-Za-z]{1,12}";
    proptest::collection::vec((field_name, nbt_leaf()), 0..6).prop_map(|fields| {
        let mut compound = nbtx::Compound::new();
        for (name, value) in fields {
            compound.insert(name.into(), value);
        }
        nbtx::Value::Compound(compound)
    })
}

fn dictionary_key() -> impl Strategy<Value = [u8; DICTIONARY_KEY_LEN]> {
    proptest::array::uniform8(any::<u8>())
}

fn metadata_dictionary() -> impl Strategy<Value = MetadataDictionary> {
    proptest::collection::vec((dictionary_key(), dictionary_entry_value()), 0..8).prop_map(
        |entries| {
            let mut dict = MetadataDictionary::new();
            for (key, value) in entries {
                dict.insert(key, MetadataDictionaryEntry::new(value));
            }
            dict
        },
    )
}

proptest! {
    /// Any dictionary built from distinct-or-not keys round-trips byte-
    /// identically: `Value::Compound` is order-preserving, and `insert`
    /// replacing in place (rather than duplicating) matches what `decode`
    /// would produce from the re-encoded bytes.
    #[test]
    fn metadata_dictionary_round_trips(dict in metadata_dictionary()) {
        let bytes = dict.encode().unwrap();
        prop_assert_eq!(MetadataDictionary::decode(&bytes).unwrap(), dict);
    }

    /// Arbitrary bytes never panic `MetadataDictionary::decode`.
    #[test]
    fn metadata_dictionary_decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..300)) {
        let _ = MetadataDictionary::decode(&bytes);
    }

    /// A truncated well-formed dictionary never panics either.
    #[test]
    fn metadata_dictionary_never_panics_on_truncated_input(
        dict in metadata_dictionary(),
        cut in 0usize..300,
    ) {
        let bytes = dict.encode().unwrap();
        let truncated = &bytes[..cut.min(bytes.len())];
        let _ = MetadataDictionary::decode(truncated);
    }
}
