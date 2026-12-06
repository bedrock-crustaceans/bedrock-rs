//! Round-trip and malformed-input property tests for actor storage: the `digp` digest, the
//! `actorprefix` records, the legacy inline `0x32` entity list and the `0x41`
//! `ActorDigestVersion`.

use crate::common as support;

use bedrock_level::actor::{
    ActorStorageKey, decode_actor_digest, decode_actor_digest_version, decode_actor_record,
    decode_legacy_entities, encode_actor_digest, encode_actor_digest_version, encode_actor_record,
    encode_legacy_entities,
};
use bedrock_level::error::Error;
use proptest::prelude::*;
use support::nbt::nbt_compound_root;

// ---------------------------------------------------------------------
// digp (actor digest)
// ---------------------------------------------------------------------

proptest! {
    /// Any flat list of 8-byte storage keys round-trips byte-identically: the only invalid
    /// encoding is a length that is not a multiple of 8.
    #[test]
    fn actor_digest_round_trips(
        keys in proptest::collection::vec(proptest::array::uniform8(any::<u8>()), 0..20),
    ) {
        let keys: Vec<ActorStorageKey> = keys;
        let bytes = encode_actor_digest(&keys);
        prop_assert_eq!(decode_actor_digest(&bytes).unwrap(), keys);
    }

    /// A length that is not a multiple of 8 is refused, and no input panics.
    #[test]
    fn actor_digest_decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..40)) {
        let result = decode_actor_digest(&bytes);
        if !bytes.len().is_multiple_of(8) {
            prop_assert!(matches!(result, Err(Error::Invalid(_))));
        }
    }

    // ---------------------------------------------------------------------
    // actorprefix records and the legacy inline 0x32 entity list
    // ---------------------------------------------------------------------

    /// Any NBT compound round-trips byte-identically through
    /// `decode_actor_record`/`encode_actor_record`.
    #[test]
    fn actor_record_round_trips(value in nbt_compound_root()) {
        let bytes = encode_actor_record(&value).unwrap();
        prop_assert_eq!(decode_actor_record(&bytes).unwrap(), value);
    }

    /// Arbitrary bytes never panic `decode_actor_record`.
    #[test]
    fn actor_record_decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..80)) {
        let _ = decode_actor_record(&bytes);
    }

    /// Any list of NBT compounds concatenates and round-trips byte-
    /// identically through the legacy `0x32` codec.
    #[test]
    fn legacy_entities_round_trips(values in proptest::collection::vec(nbt_compound_root(), 0..4)) {
        let bytes = encode_legacy_entities(&values).unwrap();
        prop_assert_eq!(decode_legacy_entities(&bytes).unwrap(), values);
    }

    /// Arbitrary bytes never panic `decode_legacy_entities`.
    #[test]
    fn legacy_entities_decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..80)) {
        let _ = decode_legacy_entities(&bytes);
    }

    // ---------------------------------------------------------------------
    // ActorDigestVersion (0x41)
    // ---------------------------------------------------------------------

    /// Any single byte round-trips.
    #[test]
    fn actor_digest_version_round_trips(version in any::<u8>()) {
        let bytes = encode_actor_digest_version(version);
        prop_assert_eq!(decode_actor_digest_version(&bytes).unwrap(), version);
    }

    /// Any length other than exactly one byte is refused, and no input panics.
    #[test]
    fn actor_digest_version_decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..8)) {
        let result = decode_actor_digest_version(&bytes);
        if bytes.len() != 1 {
            prop_assert!(matches!(result, Err(Error::Invalid(_))));
        }
    }
}
