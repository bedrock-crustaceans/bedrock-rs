//! A struct: its members in order by their JSON names, what it leaves out, and the forms of a
//! tuple, transparent and unit struct.

use bedrock_addon_core::schema::Schema;
use bedrock_addon_macros::Json;
use indexmap::IndexMap;

use super::both_backends;

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the signature `skip_write_if` calls"
)]
fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[derive(Debug, Default, Json)]
#[schema(rename_all = "camelCase")]
struct Order {
    first_one: i32,
    #[schema(rename = "minecraft:second")]
    second: String,
    absent: Option<u8>,
    present: Option<u8>,
    #[schema(skip)]
    skipped: u8,
    #[schema(skip_write)]
    unwritten: u8,
    #[schema(skip_read)]
    unread: u8,
    #[schema(omit_empty)]
    list: Vec<u8>,
    #[schema(skip_write_if = is_zero)]
    count: u32,
    ratio: f32,
    r#type: bool,
}

#[test]
fn a_struct_writes_its_fields_in_order_by_their_json_names() {
    let order = Order {
        first_one: 1,
        second: "two".into(),
        present: Some(3),
        skipped: 4,
        unwritten: 5,
        unread: 6,
        count: 7,
        ratio: 0.5,
        ..Order::default()
    };
    assert_eq!(
        both_backends(&order),
        r#"{"firstOne":1,"minecraft:second":"two","present":3,"unread":6,"count":7,"ratio":0.5,"type":false}"#
    );
}

#[test]
fn skip_write_if_calls_its_function_on_the_field() {
    let order = Order {
        list: vec![1],
        ..Order::default()
    };
    assert_eq!(
        both_backends(&order),
        r#"{"firstOne":0,"minecraft:second":"","unread":0,"list":[1],"ratio":0.0,"type":false}"#
    );
}

#[derive(Debug, Json)]
struct Pair(i32, Option<String>, #[schema(skip)] u8);

#[test]
fn a_tuple_struct_is_an_array_and_its_none_null() {
    assert_eq!(both_backends(&Pair(1, None, 9)), "[1,null]");
    assert_eq!(both_backends(&Pair(1, Some("a".into()), 9)), r#"[1,"a"]"#);
}

#[derive(Debug, Json)]
#[schema(transparent)]
struct Name(String);

#[derive(Debug, Json)]
#[schema(transparent)]
struct MaybeName(Option<Name>);

#[test]
fn a_transparent_struct_is_its_field() {
    assert_eq!(both_backends(&Name("n".into())), r#""n""#);
    assert_eq!(both_backends(&MaybeName(None)), "null");
    assert_eq!(both_backends(&MaybeName(Some(Name("m".into())))), r#""m""#);
}

#[derive(Debug, Json)]
struct Nothing;

#[test]
fn a_unit_struct_is_null() {
    assert_eq!(both_backends(&Nothing), "null");
}

#[derive(Debug, Default, Json)]
struct Emptied {
    #[schema(omit_empty)]
    list: Vec<u8>,
    #[schema(omit_empty)]
    map: IndexMap<String, u8>,
    #[schema(omit_empty)]
    text: String,
    kept: Vec<u8>,
}

#[test]
fn omit_empty_leaves_out_an_empty_member_and_writes_a_full_one() {
    assert_eq!(both_backends(&Emptied::default()), r#"{"kept":[]}"#);
    let full = Emptied {
        list: vec![1],
        map: IndexMap::from([("a".to_owned(), 2)]),
        text: "t".to_owned(),
        kept: vec![3],
    };
    assert_eq!(
        both_backends(&full),
        r#"{"list":[1],"map":{"a":2},"text":"t","kept":[3]}"#
    );
}

/// A `Schema` struct: the derive emits the same writer beside its own impls.
#[derive(Debug, PartialEq, Schema)]
struct Speed {
    #[schema(fallback = 1.0, min = 0.0)]
    speed: Option<f32>,
    #[schema(default = 2)]
    steps: i32,
}

#[test]
fn a_schema_struct_writes_as_a_json_one() {
    let speed = Speed {
        speed: None,
        steps: 2,
    };
    assert_eq!(both_backends(&speed), r#"{"steps":2}"#);
}

/// A write-only view that borrows what it writes: a lifetime parameter.
#[derive(Json)]
struct View<'a> {
    name: &'a str,
    count: Option<&'a u8>,
}

#[test]
fn a_borrowing_view_writes_what_it_borrows() {
    let count = 3;
    let view = View {
        name: "demo",
        count: Some(&count),
    };
    assert_eq!(both_backends(&view), r#"{"name":"demo","count":3}"#);
}
