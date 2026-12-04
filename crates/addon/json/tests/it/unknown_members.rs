//! `UnknownMembers`, the unknown members of one object a hand reader keeps for write-back: a
//! newtype over `IndexMap<String, json::Value>` in document order; and `Extra`, the zero-size
//! mark of a struct whose unknown members the document's table keeps.

use bedrock_addon_json::{Extra, UnknownMembers, Value};

fn number(n: i64) -> Value {
    Value::from(n)
}

#[test]
fn new_unknown_members_are_empty() {
    let extra = UnknownMembers::default();
    assert!(extra.is_empty());
    assert_eq!(extra.iter().count(), 0);
    assert_eq!(extra.get("a"), None);
}

#[test]
fn unknown_members_keep_insertion_order() {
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
fn the_extra_mark_holds_nothing() {
    assert_eq!(std::mem::size_of::<Extra>(), 0);
    assert_eq!(Extra::default(), Extra {});
}
