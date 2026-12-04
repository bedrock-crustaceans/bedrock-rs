//! What the identifier tests share: the typed read and the key two equal identifiers must be.

use bedrock_addon_core::id::{Id, Kind};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// `text` read as `T` by the crate's typed reader (`schema::read_value`); `Err` when it does
/// not read.
pub(super) fn typed<T: bedrock_addon_core::schema::FromJson>(text: &str) -> Result<T, ()> {
    let value = bedrock_addon_json::from_str_jsonc(text).map_err(|_| ())?;
    bedrock_addon_core::schema::read_value::<T>(&value).ok_or(())
}

pub(super) fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Equal values must hash equally; the canonical form decides both.
pub(super) fn assert_same_key<K: Kind>(a: &Id<K>, b: &Id<K>) {
    assert_eq!(a, b, "{a} and {b} name the same thing");
    assert_eq!(hash_of(a), hash_of(b), "{a} and {b} hash alike");
}
