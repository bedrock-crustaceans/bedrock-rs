//! The unknown members of a map's values: kept where the map's field says `keep`, told and
//! dropped where it says nothing.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{FromJson, Schema};
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{Value, from_str_jsonc};
use indexmap::IndexMap;

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Entry {
    level: Option<u8>,
}

/// A transparent newtype of a map whose field says `keep`: the word is for the map it holds.
#[derive(Debug, PartialEq, Schema)]
#[schema(transparent)]
pub struct KeptRegistry(#[schema(unknown = "keep")] IndexMap<String, Entry>);

/// Two maps of the same structs: one says `keep`, the other nothing.
#[derive(Debug, PartialEq, Schema)]
pub struct Registry {
    #[schema(unknown = "keep")]
    kept: Option<IndexMap<String, Entry>>,
    told: Option<IndexMap<String, Entry>>,
}

/// The members kept in `found`, `path/key=value`.
fn kept(found: &Diagnostics) -> Vec<String> {
    found
        .unknown()
        .iter()
        .map(|(at, key, value)| format!("{at}/{key}={value:?}"))
        .collect()
}

/// `(findings, kept members)` of `text` read as a `Registry`.
fn read(text: &str) -> (Vec<String>, Vec<String>) {
    let json: Value = from_str_jsonc(text).unwrap();
    let mut found = Diagnostics::default();
    {
        let mut read = Read::new(Reading::DOCUMENT, &mut found);
        Registry::from_json(&Node::new(&json, JsonPath::new()), &mut read);
    }
    let told = found
        .iter()
        .map(|d| format!("{} {}", d.code.id(), d.location.json_path))
        .collect();
    (told, kept(&found))
}

#[test]
fn a_map_field_that_says_keep_keeps_its_values_unknown_members_at_their_path() {
    let (told, kept) = read(r#"{"kept": {"a": {"level": 1, "zz": 5}, "b": {"yy": null}}}"#);
    assert_eq!(
        told,
        [
            "core/unrecognized_field kept/a/zz",
            "core/unrecognized_field kept/b/yy"
        ]
    );
    assert_eq!(kept, ["kept/a/zz=5", "kept/b/yy=null"]);
}

#[test]
fn a_transparent_newtype_says_keep_for_the_map_it_holds() {
    let json: Value = from_str_jsonc(r#"{"a": {"level": 1, "zz": 5}}"#).unwrap();
    let mut found = Diagnostics::default();
    {
        let mut read = Read::new(Reading::DOCUMENT, &mut found);
        let value = KeptRegistry::from_json(&Node::new(&json, JsonPath::new()), &mut read);
        assert!(value.is_some());
    }
    assert_eq!(kept(&found), ["a/zz=5"]);
}

#[test]
fn a_map_field_that_says_nothing_tells_them_and_keeps_none() {
    let (told, kept) = read(r#"{"told": {"a": {"level": 1, "zz": 5}}}"#);
    assert_eq!(told, ["core/unrecognized_field told/a/zz"]);
    assert!(kept.is_empty(), "{kept:?}");
}
