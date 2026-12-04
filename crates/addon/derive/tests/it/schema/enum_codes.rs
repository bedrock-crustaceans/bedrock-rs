//! A value that names no variant of an enum: told under the enum's own code (`invalid`), where it
//! has one, and under the reader's otherwise.

use bedrock_addon_core::diagnostic::{Diagnostics, codes};
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{FromJson, Schema};
use bedrock_addon_core::versioning::{Reading, Scalars};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{Value, from_str_jsonc};

/// An internally tagged enum that tells a tag naming no variant as an enum value.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(tag = "type", invalid = codes::INVALID_ENUM_VALUE)]
#[repr(u8)]
pub enum Coded {
    #[schema(rename = "dot")]
    Dot,
    #[schema(rename = "box")]
    Box { size: u8 },
}

/// The same enum without the key: the reader's wrong type.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(tag = "type")]
#[repr(u8)]
pub enum Uncoded {
    #[schema(rename = "dot")]
    Dot,
    #[schema(rename = "box")]
    Box { size: u8 },
}

/// An externally tagged enum that tells every value naming no variant as an enum value.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(invalid = codes::INVALID_ENUM_VALUE)]
#[repr(u8)]
pub enum Vertical {
    #[schema(rename = "absolute")]
    Absolute(i32),
    #[schema(rename = "above_bedrock")]
    AboveBedrock(i32),
}

/// An untagged enum that tells a whole number no arm takes as an invalid value.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(untagged, invalid = codes::INVALID_VALUE)]
#[repr(u8)]
pub enum Amount {
    Exact(u32),
    Range { min: Option<u32> },
}

/// A document that needs its anchor: a `null` there is no `Option`'s.
#[derive(Debug, PartialEq, Schema)]
pub struct Anchored {
    anchor: Vertical,
}

#[derive(Debug, PartialEq, Schema)]
pub struct Holds {
    keyed: Option<Coded>,
    keyed_list: Option<Vec<Coded>>,
    plain: Option<Uncoded>,
    anchor: Option<Vertical>,
    anchors: Option<Vec<Vertical>>,
    count: Option<Amount>,
}

/// What `text` read as a `T` under `reading` tells, `code path`.
fn told_as<T: FromJson>(reading: Reading, text: &str) -> Vec<String> {
    let json: Value = from_str_jsonc(text).unwrap();
    let mut found = Diagnostics::default();
    {
        let mut read = Read::new(reading, &mut found);
        T::from_json(&Node::new(&json, JsonPath::new()), &mut read);
    }
    found
        .iter()
        .map(|d| format!("{} {}", d.code.id(), d.location.json_path))
        .collect()
}

fn told(reading: Reading, text: &str) -> Vec<String> {
    told_as::<Holds>(reading, text)
}

fn document(text: &str) -> Vec<String> {
    told(Reading::DOCUMENT, text)
}

#[test]
fn a_tag_that_names_no_variant_is_the_enums_code_at_its_member() {
    assert_eq!(
        document(r#"{"keyed": {"type": "ring"}}"#),
        ["core/invalid_enum_value keyed"]
    );
}

#[test]
fn a_tag_that_names_no_variant_of_an_enum_without_a_code_is_the_readers_wrong_type() {
    assert_eq!(
        document(r#"{"plain": {"type": "ring"}}"#),
        ["core/invalid_type plain"]
    );
}

#[test]
fn a_missing_tag_is_a_missing_member_at_the_tag() {
    assert_eq!(
        document(r#"{"keyed": {"size": 1}}"#),
        ["core/missing_required_field keyed/type"]
    );
}

#[test]
fn the_code_of_a_list_element_is_told_at_the_list_as_the_read_tells_it() {
    assert_eq!(
        document(r#"{"keyed_list": [{"type": "dot"}, {"type": "ring"}]}"#),
        ["core/invalid_enum_value keyed_list"]
    );
    assert_eq!(
        document(r#"{"anchors": [{"absolute": 1}, 7]}"#),
        ["core/invalid_enum_value anchors"]
    );
}

#[test]
fn a_scalar_given_to_an_externally_tagged_enum_names_no_variant() {
    assert_eq!(
        told_as::<Anchored>(Reading::DOCUMENT, r#"{"anchor": null}"#),
        ["core/invalid_enum_value anchor"]
    );
    for scalar in ["5", "true", r#""relative""#] {
        assert_eq!(
            document(&format!(r#"{{"anchor": {scalar}}}"#)),
            ["core/invalid_enum_value anchor"],
            "{scalar}"
        );
    }
}

#[test]
fn a_key_that_names_no_variant_of_an_externally_tagged_enum_is_the_enums_code_at_the_key() {
    assert_eq!(
        document(r#"{"anchor": {"relative": 1}}"#),
        ["core/invalid_enum_value anchor/relative"]
    );
}

#[test]
fn an_array_or_an_object_of_several_members_given_to_an_externally_tagged_enum_is_the_wrong_type() {
    assert_eq!(document(r#"{"anchor": []}"#), ["core/invalid_type anchor"]);
    assert_eq!(
        document(r#"{"anchor": {"absolute": 1, "above_bedrock": 2}}"#),
        ["core/invalid_type anchor"]
    );
}

#[test]
fn a_negative_whole_number_no_arm_takes_is_the_enums_code() {
    let strict = Reading::DOCUMENT.with_scalars(Scalars::Strict);
    assert_eq!(
        told(strict, r#"{"count": -1}"#),
        ["core/invalid_value count"]
    );
    assert!(told(strict, r#"{"count": 3}"#).is_empty());
}

#[test]
fn a_value_of_another_kind_no_arm_takes_is_the_wrong_type_it_is() {
    // A real, a string, a bool and a number beyond the arm's width.
    let strict = Reading::DOCUMENT.with_scalars(Scalars::Strict);
    for token in ["0.5", r#""3""#, "true", "4294967296"] {
        assert_eq!(
            told(strict, &format!(r#"{{"count": {token}}}"#)),
            ["core/invalid_type count"],
            "{token}"
        );
    }
}
