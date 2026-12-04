//! `UnknownMembers`, the unknown members of one object a hand reader keeps for write-back: a
//! newtype over `IndexMap<String, json::Value>` in document order; and
//! `UnknownMembers`, the zero-size mark of a struct whose unknown members the document's table keeps.

use bedrock_addon_json::Value;
use bedrock_addon_json::{Extra, UnknownMembers};
use bedrock_addon_test_support::compact_text;

/// `text` read as `T` by the crate's typed reader (`schema::read_value`); `Err` when it does
/// not read.
fn typed<T: bedrock_addon_core::schema::FromJson>(text: &str) -> Result<T, ()> {
    let value = bedrock_addon_json::from_str_jsonc(text).map_err(|_| ())?;
    bedrock_addon_core::schema::read_value::<T>(&value).ok_or(())
}

fn number(n: i64) -> Value {
    Value::from(n)
}

#[test]
fn a_new_extra_is_empty() {
    let extra = UnknownMembers::default();
    assert!(extra.is_empty());
    assert_eq!(extra.iter().count(), 0);
    assert_eq!(extra.get("a"), None);
}

#[test]
fn extra_keeps_insertion_order() {
    let mut extra = UnknownMembers::default();
    assert_eq!(extra.insert("b".into(), number(1)), None);
    assert_eq!(extra.insert("a".into(), number(2)), None);
    assert!(!extra.is_empty());
    let keys: Vec<&str> = extra.iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ["b", "a"]);
}

#[test]
fn inserting_a_present_key_replaces_it_in_place() {
    let mut extra = UnknownMembers::default();
    extra.insert("b".into(), number(1));
    extra.insert("a".into(), number(2));
    assert_eq!(extra.insert("b".into(), number(3)), Some(number(1)));
    let entries: Vec<(&str, &Value)> = extra.iter().collect();
    assert_eq!(entries, [("b", &number(3)), ("a", &number(2))]);
}

#[test]
fn removing_a_member_keeps_the_order_of_the_rest() {
    let mut extra = UnknownMembers::default();
    for (i, key) in ["a", "b", "c"].into_iter().enumerate() {
        extra.insert(key.into(), number(i64::try_from(i).unwrap()));
    }
    assert_eq!(extra.remove("a"), Some(number(0)));
    assert_eq!(extra.remove("a"), None);
    let keys: Vec<&str> = extra.iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ["b", "c"]);
    assert_eq!(extra.get("c"), Some(&number(2)));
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

#[test]
fn the_extra_mark_holds_nothing() {
    assert_eq!(std::mem::size_of::<Extra>(), 0);
    assert_eq!(Extra::default(), Extra {});
}
