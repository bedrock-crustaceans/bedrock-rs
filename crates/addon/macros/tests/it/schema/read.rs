//! The read a `Schema` type gets (`FromJson`): its hygiene, the null rule over a member a
//! `read_with` function reads, and a member's own code for a negative number.

use bedrock_addon_core::diagnostic::{Diagnostics, codes};
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{FromJson, Schema};
use bedrock_addon_core::versioning::{NullHandling, Reading, Scalars};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{Value, from_str_jsonc};

/// `code path` of each finding in `found`.
fn told(found: &Diagnostics) -> Vec<String> {
    found
        .iter()
        .map(|d| format!("{} {}", d.code.id(), d.location.json_path))
        .collect()
}

/// A level, read doubled.
fn read(node: &Node<'_>, read: &mut Read<'_>) -> Option<u8> {
    u8::from_json(node, read).map(|level| level * 2)
}

fn tag() -> u8 {
    9
}

/// A read function named `read` and a default from a function named `tag`: the family's own
/// items, which the emitted read must not take for its locals.
#[derive(Debug, PartialEq, Schema)]
struct Shadowed {
    #[schema(read_with = read)]
    level: u8,
    #[schema(default = tag())]
    key: u8,
    member: Option<u8>,
}

#[test]
fn a_family_s_own_names_are_not_the_read_s_locals() {
    let json: Value = from_str_jsonc(r#"{"level": 2, "member": 1}"#).unwrap();
    let mut found = Diagnostics::default();
    let mut reader = Read::new(Reading::DOCUMENT, &mut found);
    let value = Shadowed::from_json(&Node::new(&json, JsonPath::new()), &mut reader);
    assert_eq!(
        value,
        Some(Shadowed {
            level: 4,
            key: 9,
            member: Some(1)
        })
    );
}

fn whole(node: &Node<'_>, read: &mut Read<'_>) -> Option<Value> {
    Value::from_json(node, read)
}

/// A member kept whole as `Value`, which holds a `null`, read by a `read_with` fn: the fn
/// never sees a `null`, the null rule refuses it as it does every other member's.
#[derive(Debug, PartialEq, Schema)]
struct Notes {
    #[schema(read_with = whole)]
    refused: Option<Value>,
    held: Option<Value>,
}

/// `text` read as [`Notes`] under the null rule that refuses a `null`.
fn notes(text: &str) -> (Option<Notes>, Vec<String>) {
    let json: Value = from_str_jsonc(text).unwrap();
    let mut found = Diagnostics::default();
    let reading = Reading::DOCUMENT;
    let mut reader = Read::new(reading, &mut found).null(NullHandling::Rejected);
    let value = Notes::from_json(&Node::new(&json, JsonPath::new()), &mut reader);
    (value, told(&found))
}

#[test]
fn a_null_of_a_member_read_by_the_type_is_its_absence() {
    let (value, told) = notes(r#"{"held": null}"#);
    assert_eq!(
        value,
        Some(Notes {
            refused: None,
            held: None
        })
    );
    assert!(told.is_empty(), "{told:?}");
}

#[test]
fn a_null_a_read_with_fn_would_hold_is_refused_by_the_null_rule() {
    let (value, told) = notes(r#"{"refused": null}"#);
    assert_eq!(value, None);
    assert_eq!(told, ["core/invalid_type refused"]);
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Quota {
    #[schema(negative = codes::INVALID_VALUE)]
    min: Option<u32>,
    max: Option<u32>,
}

fn quota(reading: Reading, text: &str) -> Vec<String> {
    let json: Value = from_str_jsonc(text).unwrap();
    let mut found = Diagnostics::default();
    {
        let mut read = Read::new(reading, &mut found);
        Quota::from_json(&Node::new(&json, JsonPath::new()), &mut read);
    }
    told(&found)
}

#[test]
fn a_negative_whole_number_is_the_members_code_under_the_strict_and_the_converting_profile() {
    let strict = Reading::DOCUMENT.with_scalars(Scalars::Strict);
    for reading in [Reading::DOCUMENT, strict] {
        assert_eq!(quota(reading, r#"{"min": -1}"#), ["core/invalid_value min"]);
        // The member's own rule for any other value.
        assert_eq!(quota(reading, r#"{"min": 1.5}"#), ["core/invalid_type min"]);
    }
}

#[test]
fn a_negative_number_given_to_a_member_without_the_key_is_told_in_the_profiles_words() {
    // A wrong type under the strict profile, an invalid value under the converting one.
    let strict = Reading::DOCUMENT.with_scalars(Scalars::Strict);
    assert_eq!(quota(strict, r#"{"max": -1}"#), ["core/invalid_type max"]);
    assert_eq!(
        quota(Reading::DOCUMENT, r#"{"max": -1}"#),
        ["core/invalid_value max"]
    );
}

#[test]
fn a_number_beyond_the_width_is_no_negative_one() {
    let strict = Reading::DOCUMENT.with_scalars(Scalars::Strict);
    assert_eq!(
        quota(strict, r#"{"min": 4294967296}"#),
        ["core/invalid_type min"]
    );
}
