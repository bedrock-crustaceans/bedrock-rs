//! `OneOrMany`: the one form and the array form read and write as written, and the walks
//! step into the array form only.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::schema::{Schema, SchemaCx};
use bedrock_addon_core::shared::EventTrigger;
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::JsonPath;
use bedrock_addon_shared_shapes::OneOrMany;
use bedrock_addon_test_support::value::round_trip;

#[test]
fn a_single_value_is_the_one_form() {
    let one: OneOrMany<String> = round_trip(r#""a""#);
    assert_eq!(one, OneOrMany::One("a".to_owned()));
    assert_eq!(one.as_slice(), ["a"]);
    assert!(!one.is_many());
}

#[test]
fn an_array_is_the_many_form() {
    let many: OneOrMany<String> = round_trip(r#"["a", "b"]"#);
    assert_eq!(many.as_slice(), ["a", "b"]);
    assert_eq!(many.len(), 2);
}

#[test]
fn one_value_in_an_array_stays_an_array() {
    let single: OneOrMany<String> = round_trip(r#"["a"]"#);
    assert!(single.is_many());
    assert_eq!(single.into_vec(), ["a"]);
}

#[test]
fn an_empty_array_is_the_empty_many_form() {
    let empty: OneOrMany<String> = round_trip("[]");
    assert!(empty.is_empty());
}

#[test]
fn the_default_is_the_empty_many_form() {
    assert_eq!(OneOrMany::<i32>::default(), OneOrMany::Many(Vec::new()));
}

#[derive(Clone, Debug, PartialEq, Schema)]
struct Bounded {
    #[schema(max = 1)]
    level: i32,
}

#[derive(Clone, Debug, PartialEq, Schema)]
struct Holder {
    entries: OneOrMany<Bounded>,
    on_hit: Option<OneOrMany<EventTrigger>>,
}

/// The paths of the findings of `holder`'s check.
fn checked(holder: &mut Holder) -> Vec<String> {
    let mut found = Diagnostics::default();
    holder.check(&mut SchemaCx::new(
        Reading::DOCUMENT,
        JsonPath::new(),
        &mut found,
    ));
    found
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect()
}

#[test]
fn the_check_steps_into_the_array_form_only() {
    let mut one: Holder = round_trip(r#"{"entries": {"level": 2}}"#);
    assert_eq!(checked(&mut one), ["entries/level"]);
    let mut many: Holder = round_trip(r#"{"entries": [{"level": 0}, {"level": 2}]}"#);
    assert_eq!(checked(&mut many), ["entries/1/level"]);
    assert_eq!(Holder::triggers(), ["on_hit", "on_hit[]"]);
}

#[test]
fn a_vec_converts_to_the_many_form() {
    assert_eq!(OneOrMany::from(vec![3, 4]), OneOrMany::Many(vec![3, 4]));
}

#[test]
fn iterates_by_value_and_by_reference() {
    let one = OneOrMany::One(1);
    let many = OneOrMany::Many(vec![1, 2]);
    assert_eq!((&one).into_iter().copied().collect::<Vec<_>>(), [1]);
    assert_eq!(many.iter().copied().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(one.len(), 1);
    assert_eq!(many.len(), 2);
    assert_eq!(many.into_iter().sum::<i32>(), 3);
    assert_eq!(OneOrMany::One(3).into_iter().sum::<i32>(), 3);
}

#[test]
fn reads_as_a_slice() {
    assert_eq!(OneOrMany::One(7).as_slice(), [7]);
    assert_eq!(OneOrMany::Many(vec![1, 2, 3]).as_slice(), [1, 2, 3]);
}

#[test]
fn the_reader_takes_an_array_as_the_many_form_and_any_other_value_as_the_one() {
    use bedrock_addon_core::read::{Node, Read};
    use bedrock_addon_core::schema::FromJson;
    use bedrock_addon_json::from_str_jsonc;
    let read = |text: &str| {
        let json: bedrock_addon_json::Value = from_str_jsonc(text).unwrap();
        let mut found = Diagnostics::default();
        let mut read = Read::new(Reading::DOCUMENT, &mut found);
        let value = OneOrMany::<String>::from_json(&Node::new(&json, JsonPath::new()), &mut read);
        let paths: Vec<String> = found
            .iter()
            .map(|f| f.location.json_path.to_string())
            .collect();
        (value, paths)
    };
    assert_eq!(read(r#""a""#).0, Some(OneOrMany::One("a".to_owned())));
    assert_eq!(
        read(r#"["a", "b"]"#).0,
        Some(OneOrMany::Many(vec!["a".to_owned(), "b".to_owned()]))
    );
    // A value the element type refuses is told at it, as one or inside the array.
    assert_eq!(read("{}"), (None, vec![String::new()]));
    assert_eq!(read(r#"["a", {}]"#), (None, vec!["1".to_owned()]));
}
