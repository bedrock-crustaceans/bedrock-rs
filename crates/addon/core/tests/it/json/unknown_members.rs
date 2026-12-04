//! `UnknownMembers` read by the typed reader: as its map, and left empty where its field is
//! skipped.

use bedrock_addon_json::UnknownMembers;
use bedrock_addon_test_support::compact_text;

/// `text` read as `T` by the crate's typed reader (`schema::read_value`); `Err` when it does
/// not read.
fn typed<T: bedrock_addon_core::schema::FromJson>(text: &str) -> Result<T, ()> {
    let value = bedrock_addon_json::from_str_jsonc(text).map_err(|_| ())?;
    bedrock_addon_core::schema::read_value::<T>(&value).ok_or(())
}

#[test]
fn unknown_members_read_and_write_as_their_map() {
    let extra: UnknownMembers = typed(r#"{ "z": 1, "a": [true] }"#).unwrap();
    let keys: Vec<&str> = extra.iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ["z", "a"]);
    assert_eq!(compact_text(&extra).unwrap(), r#"{"z":1,"a":[true]}"#);
}

#[derive(Debug, PartialEq, bedrock_addon_core::schema::Schema)]
struct Keeps {
    #[schema(default)]
    known: u32,
    #[schema(skip)]
    extra: UnknownMembers,
}

#[test]
fn a_skipped_extra_field_is_left_empty_by_the_deserialiser() {
    let parsed: Keeps = typed(r#"{ "known": 1 }"#).unwrap();
    assert_eq!(parsed.known, 1);
    assert!(parsed.extra.is_empty());
}
