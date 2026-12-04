//! Expansion tests for the writer the derives emit: the exact bytes of every form, the text
//! writer and the `Value` backend required to agree, and the cases where the writer made a
//! decision, each with its own test.
#![allow(
    dead_code,
    reason = "a field the writer leaves out (`skip`, `skip_write`, a marker) is held, never read"
)]

use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_derive::Json;
use bedrock_addon_json::{
    EncodeError, Members, ToJson, ToJsonMembers, Unknowns, Unrepresentable, Writing, to_text_with,
    to_value,
};
use bedrock_addon_json::{Extra, UnknownMembers};
use bedrock_addon_json::{Value, WriteStyle};
use indexmap::IndexMap;

/// What the derived writer writes of `value`, on one line.
fn new<T: ToJson>(value: &T) -> String {
    new_with(value, Writing::REAL)
}

fn new_with<T: ToJson>(value: &T, writing: Writing) -> String {
    to_text_with(value, WriteStyle::COMPACT, writing).expect("the derived writer writes the value")
}

/// What the derived writer's value backend builds of `value`, written as text.
fn new_value<T: ToJson>(value: &T, writing: Writing) -> String {
    let built = to_value(value, writing).expect("the derived writer builds the value");
    new(&built)
}

/// The derived writer's text of `value`, required to be the value backend's too.
fn both_backends<T: ToJson>(value: &T) -> String {
    both_backends_with(value, Writing::REAL)
}

/// [`both_backends`] by `writing`.
fn both_backends_with<T: ToJson>(value: &T, writing: Writing) -> String {
    let text = new_with(value, writing);
    assert_eq!(new_value(value, writing), text, "the two backends differ");
    text
}

/// Where and why the derived writer refuses `value`, on both backends (required equal).
fn refusal<T: ToJson>(value: &T, writing: Writing) -> (String, Unrepresentable) {
    let text = to_text_with(value, WriteStyle::COMPACT, writing).map(|_| ());
    let built = to_value(value, writing).map(|_| ());
    assert_eq!(text, built, "the backends refuse differently");
    match text {
        Err(EncodeError::NotRepresentable { at, what }) => (at.to_string(), what),
        other => panic!("written: {other:?}"),
    }
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the signature `skip_write_if` calls"
)]
fn is_zero(n: &u32) -> bool {
    *n == 0
}

// ---------------------------------------------------------------------------------------------
// Structs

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
    assert_eq!(both_backends_with(&Nothing, Writing::REAL), "null");
}

// ---------------------------------------------------------------------------------------------
// Flatten

#[derive(Debug, Default, Json)]
struct Base {
    a: i32,
    b: Option<i32>,
}

#[derive(Debug, Default, Json)]
struct Middle {
    m: i32,
    #[schema(flatten)]
    base: Base,
}

#[derive(Debug, Default, Json)]
struct Flat {
    id: String,
    #[schema(flatten)]
    middle: Middle,
    #[schema(flatten)]
    maybe: Option<Other>,
    tail: bool,
}

#[derive(Debug, Default, Json)]
struct Other {
    o: i32,
}

#[test]
fn a_flattened_struct_writes_its_members_in_its_place_nested_too() {
    let flat = Flat {
        id: "x".into(),
        middle: Middle {
            m: 1,
            base: Base { a: 2, b: None },
        },
        maybe: None,
        tail: true,
    };
    assert_eq!(
        both_backends(&flat),
        r#"{"id":"x","m":1,"a":2,"tail":true}"#
    );
}

#[test]
fn a_flattened_option_writes_its_value_members_or_none() {
    let flat = Flat {
        maybe: Some(Other { o: 3 }),
        ..Flat::default()
    };
    assert_eq!(
        both_backends(&flat),
        r#"{"id":"","m":0,"a":0,"o":3,"tail":false}"#
    );
}

#[derive(Debug, Default, Json)]
struct WithMap {
    first: i32,
    #[schema(flatten)]
    rest: IndexMap<String, i32>,
    last: i32,
}

#[test]
fn a_flattened_map_writes_its_entries_in_its_place() {
    let with = WithMap {
        first: 1,
        rest: [("x".to_owned(), 2), ("y".to_owned(), 3)]
            .into_iter()
            .collect(),
        last: 4,
    };
    assert_eq!(both_backends(&with), r#"{"first":1,"x":2,"y":3,"last":4}"#);
}

#[test]
fn a_member_written_twice_into_one_object_is_refused_on_both_backends() {
    // A flattened map's entry named like a member of the owner.
    let with = WithMap {
        first: 1,
        rest: [("first".to_owned(), 2)].into_iter().collect(),
        last: 4,
    };
    assert_eq!(
        refusal(&with, Writing::REAL),
        ("first".to_owned(), Unrepresentable::Unsupported)
    );
    // A flattened struct's member named like another flattened one's.
    let flat = Flat {
        maybe: Some(Other { o: 3 }),
        middle: Middle {
            base: Base { a: 1, b: None },
            ..Middle::default()
        },
        ..Flat::default()
    };
    let twice = Twice {
        base: flat.middle.base,
        again: Base { a: 2, b: None },
    };
    assert_eq!(
        refusal(&twice, Writing::REAL),
        ("a".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Default, Json)]
struct Twice {
    #[schema(flatten)]
    base: Base,
    #[schema(flatten)]
    again: Base,
}

#[derive(Debug, Json)]
struct Wrapper<O> {
    name: String,
    #[schema(flatten)]
    inner: O,
}

#[test]
fn a_flattened_type_parameter_writes_the_members_of_its_type() {
    let wrapper = Wrapper {
        name: "w".into(),
        inner: Base { a: 1, b: Some(2) },
    };
    assert_eq!(both_backends(&wrapper), r#"{"name":"w","a":1,"b":2}"#);
}

#[derive(Debug, Json)]
#[schema(tag = "kind", rename_all = "snake_case")]
#[repr(u8)]
enum Kind {
    Plain,
    Sized { size: i32, label: Option<String> },
    Wrapped(Base),
    Deeper(Inner),
}

#[derive(Debug, Json)]
#[schema(tag = "inner")]
#[repr(u8)]
enum Inner {
    Leaf { v: i32 },
}

#[derive(Debug, Json)]
struct Tagged {
    id: i32,
    #[schema(flatten)]
    kind: Kind,
    after: bool,
}

#[test]
fn a_flattened_internally_tagged_enum_writes_its_tag_then_its_variant() {
    let sized = Tagged {
        id: 1,
        kind: Kind::Sized {
            size: 2,
            label: Some("l".into()),
        },
        after: true,
    };
    assert_eq!(
        both_backends(&sized),
        r#"{"id":1,"kind":"sized","size":2,"label":"l","after":true}"#
    );
    let wrapped = Tagged {
        kind: Kind::Wrapped(Base { a: 3, b: Some(4) }),
        ..sized
    };
    assert_eq!(
        both_backends(&wrapped),
        r#"{"id":1,"kind":"wrapped","a":3,"b":4,"after":true}"#
    );
}

#[test]
fn a_flattened_tagged_enum_in_a_flattened_variant_writes_both_tags() {
    let deeper = Tagged {
        id: 1,
        kind: Kind::Deeper(Inner::Leaf { v: 4 }),
        after: true,
    };
    // Both tags are written, the inner one too.
    assert_eq!(
        both_backends_with(&deeper, Writing::REAL),
        r#"{"id":1,"kind":"deeper","inner":"Leaf","v":4,"after":true}"#
    );
}

#[test]
fn a_flattened_unit_variant_writes_its_tag() {
    let plain = Tagged {
        id: 1,
        kind: Kind::Plain,
        after: false,
    };
    // A flattened unit variant writes its tag.
    assert_eq!(
        both_backends_with(&plain, Writing::REAL),
        r#"{"id":1,"kind":"plain","after":false}"#
    );
}

#[test]
fn a_none_in_a_flattened_newtype_variant_is_left_out() {
    let wrapped = Tagged {
        id: 1,
        kind: Kind::Wrapped(Base { a: 3, b: None }),
        after: true,
    };
    // The `None` of a struct a flattened newtype variant holds is left out.
    assert_eq!(
        both_backends_with(&wrapped, Writing::REAL),
        r#"{"id":1,"kind":"wrapped","a":3,"after":true}"#
    );
}

#[test]
fn a_none_in_a_flattened_variant_is_left_out() {
    let sized = Tagged {
        id: 1,
        kind: Kind::Sized {
            size: 2,
            label: None,
        },
        after: true,
    };
    // The `None` of a variant is left out.
    assert_eq!(
        both_backends_with(&sized, Writing::REAL),
        r#"{"id":1,"kind":"sized","size":2,"after":true}"#
    );
}

#[derive(Debug, Json)]
#[repr(u8)]
enum Payload {
    #[schema(rename = "minecraft:a")]
    A(Base),
    #[schema(rename = "minecraft:b")]
    B { x: i32 },
}

#[derive(Debug, Json)]
struct Keyed {
    format: i32,
    #[schema(flatten)]
    payload: Payload,
}

#[test]
fn a_flattened_externally_tagged_enum_writes_its_variant_as_a_member() {
    let a = Keyed {
        format: 1,
        payload: Payload::A(Base { a: 2, b: None }),
    };
    assert_eq!(both_backends(&a), r#"{"format":1,"minecraft:a":{"a":2}}"#);
    let b = Keyed {
        format: 1,
        payload: Payload::B { x: 3 },
    };
    assert_eq!(both_backends(&b), r#"{"format":1,"minecraft:b":{"x":3}}"#);
}

// ---------------------------------------------------------------------------------------------
// Enums

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Json)]
#[schema(rename_all = "snake_case")]
#[repr(u8)]
enum Slot {
    MainHand,
    #[schema(rename = "off")]
    OffHand,
}

#[test]
fn a_string_enum_is_its_name() {
    assert_eq!(both_backends(&Slot::MainHand), r#""main_hand""#);
    assert_eq!(both_backends(&Slot::OffHand), r#""off""#);
}

#[test]
fn a_map_keyed_by_a_string_enum_is_an_object_of_its_names() {
    let map: IndexMap<Slot, i32> = [(Slot::MainHand, 1), (Slot::OffHand, 2)]
        .into_iter()
        .collect();
    // A key is named by the variant's JSON name.
    assert_eq!(
        both_backends_with(&map, Writing::REAL),
        r#"{"main_hand":1,"off":2}"#
    );
}

#[derive(Debug, Json)]
#[repr(u8)]
enum External {
    Unit,
    New(i32),
    Pair(i32, String),
    Named { x: i32, y: Option<i32> },
    Empty {},
}

#[test]
fn an_externally_tagged_enum_is_its_name_or_an_object_of_one_member() {
    assert_eq!(both_backends(&External::Unit), r#""Unit""#);
    assert_eq!(both_backends(&External::New(1)), r#"{"New":1}"#);
    assert_eq!(
        both_backends(&External::Pair(1, "a".into())),
        r#"{"Pair":[1,"a"]}"#
    );
    assert_eq!(
        both_backends(&External::Named { x: 1, y: Some(2) }),
        r#"{"Named":{"x":1,"y":2}}"#
    );
    assert_eq!(both_backends(&External::Empty {}), r#"{"Empty":{}}"#);
}

#[test]
fn a_none_in_a_struct_variant_is_left_out() {
    let named = External::Named { x: 1, y: None };
    // A `None` is left out.
    assert_eq!(
        both_backends_with(&named, Writing::REAL),
        r#"{"Named":{"x":1}}"#
    );
}

#[test]
fn an_internally_tagged_enum_is_an_object_with_its_tag_first() {
    assert_eq!(both_backends(&Kind::Plain), r#"{"kind":"plain"}"#);
    assert_eq!(
        both_backends(&Kind::Sized {
            size: 1,
            label: Some("l".into())
        }),
        r#"{"kind":"sized","size":1,"label":"l"}"#
    );
    assert_eq!(
        both_backends(&Kind::Wrapped(Base { a: 1, b: Some(2) })),
        r#"{"kind":"wrapped","a":1,"b":2}"#
    );
    assert_eq!(
        both_backends(&Kind::Deeper(Inner::Leaf { v: 1 })),
        r#"{"kind":"deeper","inner":"Leaf","v":1}"#
    );
}

#[derive(Debug, Json)]
#[schema(tag = "t")]
#[repr(u8)]
enum TaggedTuple {
    Pair(i32, i32),
}

#[test]
fn an_internally_tagged_tuple_variant_is_refused() {
    assert_eq!(
        refusal(&TaggedTuple::Pair(1, 2), Writing::REAL),
        (String::new(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Json)]
#[schema(tag = "t", content = "c")]
#[repr(u8)]
enum Adjacent {
    Unit,
    New(i32),
    Pair(i32, i32),
    Named { x: i32 },
}

#[test]
fn an_adjacently_tagged_enum_is_its_tag_and_its_content() {
    assert_eq!(both_backends(&Adjacent::Unit), r#"{"t":"Unit"}"#);
    assert_eq!(both_backends(&Adjacent::New(1)), r#"{"t":"New","c":1}"#);
    assert_eq!(
        both_backends(&Adjacent::Pair(1, 2)),
        r#"{"t":"Pair","c":[1,2]}"#
    );
    assert_eq!(
        both_backends(&Adjacent::Named { x: 1 }),
        r#"{"t":"Named","c":{"x":1}}"#
    );
}

#[derive(Debug, Json)]
#[schema(untagged)]
#[repr(u8)]
enum Untagged {
    Unit,
    Num(i32),
    Pair(i32, i32),
    Named { x: i32, y: Option<i32> },
}

#[test]
fn an_untagged_enum_is_its_payload() {
    assert_eq!(both_backends(&Untagged::Unit), r#""Unit""#);
    assert_eq!(both_backends(&Untagged::Num(1)), "1");
    assert_eq!(both_backends(&Untagged::Pair(1, 2)), "[1,2]");
    assert_eq!(
        both_backends(&Untagged::Named { x: 1, y: Some(2) }),
        r#"{"x":1,"y":2}"#
    );
}

// ---------------------------------------------------------------------------------------------
// Proxies and opaque values

/// Why a proxy conversion failed.
#[derive(Debug)]
struct Refused;

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("refused")
    }
}

/// A ratio, written through a `Value` proxy that widens it to `f64`.
#[derive(Debug, Json)]
#[schema(via = Value)]
struct Ratio(f32);

impl TryFrom<&Ratio> for Value {
    type Error = Refused;

    fn try_from(ratio: &Ratio) -> Result<Self, Refused> {
        Ok(Value::from(f64::from(ratio.0)))
    }
}

impl TryFrom<Value> for Ratio {
    type Error = Refused;

    #[allow(clippy::cast_possible_truncation, reason = "a test proxy")]
    fn try_from(value: Value) -> Result<Self, Refused> {
        let number = value.as_number().ok_or(Refused)?;
        Ok(Ratio(number.as_f64() as f32))
    }
}

#[test]
fn a_proxied_float_is_written_at_its_declared_width() {
    // The float is written at its declared width, not the proxy's widened double.
    assert_eq!(new(&Ratio(0.1)), "0.1");
    assert_eq!(new_value(&Ratio(0.1), Writing::REAL), "0.1");
}

/// A count written through a `Value` proxy that refuses a negative one.
#[derive(Debug, Json)]
#[schema(via = Value)]
struct Count(i32);

impl TryFrom<&Count> for Value {
    type Error = Refused;

    fn try_from(count: &Count) -> Result<Self, Refused> {
        if count.0 < 0 {
            return Err(Refused);
        }
        Ok(Value::from(format!("#{}", count.0).as_str()))
    }
}

impl TryFrom<Value> for Count {
    type Error = Refused;

    fn try_from(_: Value) -> Result<Self, Refused> {
        Err(Refused)
    }
}

#[derive(Debug, Json)]
struct Counts {
    list: Vec<Count>,
    #[schema(via = Value)]
    field: Celsius,
    #[schema(via = Shown)]
    maybe: Option<Celsius>,
}

/// The text a field's proxy writes.
#[derive(Debug, Json)]
#[schema(transparent)]
struct Shown(String);

/// A temperature, written through its field's proxy.
#[derive(Debug, Clone, Copy)]
struct Celsius(i32);

impl TryFrom<&Celsius> for Value {
    type Error = Refused;

    fn try_from(c: &Celsius) -> Result<Self, Refused> {
        Ok(Value::from(format!("{}C", c.0).as_str()))
    }
}

impl TryFrom<&Option<Celsius>> for Shown {
    type Error = Refused;

    fn try_from(c: &Option<Celsius>) -> Result<Self, Refused> {
        Ok(Shown(c.map_or_else(String::new, |c| format!("{}C?", c.0))))
    }
}

impl TryFrom<Value> for Celsius {
    type Error = Refused;

    fn try_from(_: Value) -> Result<Self, Refused> {
        Err(Refused)
    }
}

impl TryFrom<Shown> for Option<Celsius> {
    type Error = Refused;

    fn try_from(_: Shown) -> Result<Self, Refused> {
        Err(Refused)
    }
}

#[test]
fn a_container_and_a_field_proxy_write_their_proxy() {
    let counts = Counts {
        list: vec![Count(1), Count(2)],
        field: Celsius(20),
        maybe: Some(Celsius(5)),
    };
    assert_eq!(
        both_backends(&counts),
        r##"{"list":["#1","#2"],"field":"20C","maybe":"5C?"}"##
    );
    let none = Counts {
        maybe: None,
        ..counts
    };
    assert_eq!(
        both_backends(&none),
        r##"{"list":["#1","#2"],"field":"20C"}"##
    );
}

#[test]
fn a_failed_proxy_conversion_is_refused_at_its_path() {
    let counts = Counts {
        list: vec![Count(1), Count(-1)],
        field: Celsius(0),
        maybe: None,
    };
    let refused = refusal(&counts, Writing::REAL);
    assert_eq!(refused, ("list/1".to_owned(), Unrepresentable::Unsupported));
}

/// A type with no writer of its own.
#[derive(Debug, Default)]
struct Undescribed(u8);

/// `Undescribed` as its number, the hand writer a field names.
fn as_number(value: &Undescribed, w: &mut bedrock_addon_json::Writer) -> Result<(), EncodeError> {
    w.write(&value.0)
}

#[derive(Debug, Default, Json)]
struct WrittenWith {
    shown: i32,
    #[schema(write_with = as_number)]
    number: Undescribed,
    #[schema(write_with = as_number)]
    maybe: Option<Undescribed>,
    #[schema(write_with = bedrock_addon_json::refused)]
    hidden: Undescribed,
}

#[test]
fn a_field_written_with_a_function_is_what_the_function_writes() {
    let value = WrittenWith {
        shown: 1,
        number: Undescribed(2),
        maybe: Some(Undescribed(3)),
        hidden: Undescribed(4),
    };
    assert_eq!(
        refusal(&value, Writing::REAL),
        ("hidden".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Default, Json)]
struct WrittenWithout {
    #[schema(write_with = as_number)]
    number: Undescribed,
    #[schema(write_with = as_number)]
    maybe: Option<Undescribed>,
}

#[test]
fn a_function_writes_the_value_of_a_some_and_a_none_is_no_member() {
    let mut value = WrittenWithout {
        number: Undescribed(2),
        maybe: Some(Undescribed(3)),
    };
    assert_eq!(both_backends(&value), r#"{"number":2,"maybe":3}"#);
    value.maybe = None;
    assert_eq!(both_backends(&value), r#"{"number":2}"#);
}

#[derive(Debug, Default, Json)]
struct Withheld {
    #[schema(write_with = bedrock_addon_json::refused)]
    held: Option<Undescribed>,
}

#[test]
fn an_option_field_that_is_refused_follows_the_option_rule() {
    assert_eq!(both_backends(&Withheld::default()), "{}");
    let refused = refusal(
        &Withheld {
            held: Some(Undescribed(1)),
        },
        Writing::REAL,
    );
    assert_eq!(refused, ("held".to_owned(), Unrepresentable::Unsupported));
}

#[derive(Debug, Default, Json)]
#[schema(write_with = bedrock_addon_json::refused)]
struct Sealed {
    _inner: Undescribed,
}

#[test]
fn a_type_written_with_refused_is_refused_at_its_path() {
    let refused = refusal(&vec![Sealed::default()], Writing::REAL);
    assert_eq!(refused, ("0".to_owned(), Unrepresentable::Unsupported));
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

// ---------------------------------------------------------------------------------------------
// Unknown members and the `Extra` marker

#[derive(Debug, Default, Json)]
struct Kept {
    k: i32,
    absent: Option<i32>,
    #[schema(flatten)]
    base: Base,
    #[schema(skip)]
    marker: Extra,
    extra: UnknownMembers,
    after: i32,
}

fn kept(unknown: &[(&str, i64)]) -> Kept {
    Kept {
        k: 1,
        base: Base { a: 2, b: Some(3) },
        extra: unknown
            .iter()
            .map(|(k, v)| ((*k).to_owned(), Value::from(*v)))
            .collect(),
        after: 4,
        ..Kept::default()
    }
}

#[test]
fn unknown_members_come_after_the_objects_own() {
    // The unknown members follow the object's own, not a member of their own.
    let kept = kept(&[("z", 9), ("b", 8), ("absent", 7)]);
    assert_eq!(
        both_backends_with(&kept, Writing::REAL),
        r#"{"k":1,"a":2,"b":3,"after":4,"z":9,"absent":7}"#
    );
}

#[test]
fn an_unknown_member_named_like_a_field_is_refused_by_none_named_known() {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    let refused = refusal(&kept(&[("z", 9), ("absent", 7)]), writing);
    assert_eq!(refused, ("absent".to_owned(), Unrepresentable::Unsupported));
    assert_eq!(
        both_backends_with(&kept(&[("z", 9)]), writing),
        r#"{"k":1,"a":2,"b":3,"after":4,"z":9}"#
    );
    let refused = refusal(&kept(&[("z", 9)]), Writing::REAL.unknown(Unknowns::Refused));
    assert_eq!(refused, ("z".to_owned(), Unrepresentable::Unsupported));
}

#[derive(Debug, Default, Json)]
struct Held {
    a: i32,
    #[schema(skip)]
    private: i32,
    rest: UnknownMembers,
    marker: Extra,
}

#[test]
fn the_unknown_members_field_and_the_marker_declare_no_name() {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    let held = |name: &str| Held {
        rest: [(name.to_owned(), Value::from(1))].into_iter().collect(),
        ..Held::default()
    };
    // The names of the two fields that hold what no field takes are free names ...
    assert_eq!(
        both_backends_with(&held("rest"), writing),
        r#"{"a":0,"rest":1}"#
    );
    assert_eq!(
        both_backends_with(&held("marker"), writing),
        r#"{"a":0,"marker":1}"#
    );
    // ... a field that is not written is the owner's still: its name stays taken.
    let refused = refusal(&held("private"), writing);
    assert_eq!(
        refused,
        ("private".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Json)]
#[schema(tag = "kind")]
#[repr(u8)]
enum Holding {
    Named {
        a: Option<i32>,
        rest: UnknownMembers,
    },
}

#[derive(Debug, Json)]
enum HoldingOuter {
    Named {
        a: Option<i32>,
        rest: UnknownMembers,
    },
}

#[test]
fn a_struct_variant_declares_its_own_field_names() {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    let rest: UnknownMembers = [("a".to_owned(), Value::from(1))].into_iter().collect();
    let refused = refusal(
        &Holding::Named {
            a: None,
            rest: rest.clone(),
        },
        writing,
    );
    assert_eq!(refused, ("a".to_owned(), Unrepresentable::Unsupported));
    let refused = refusal(&HoldingOuter::Named { a: None, rest }, writing);
    assert_eq!(
        refused,
        ("Named/a".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Default, Json)]
struct Marked {
    a: i32,
    extra: Extra,
}

#[test]
fn an_extra_marker_writes_nothing() {
    // The marker writes nothing.
    assert_eq!(
        both_backends_with(&Marked::default(), Writing::REAL),
        r#"{"a":0}"#
    );
}

// ---------------------------------------------------------------------------------------------
// Floats, errors, `Schema`

#[derive(Debug, Json)]
struct Floats {
    single: f32,
    double: f64,
    list: Vec<f32>,
}

#[test]
fn a_float_is_the_shortest_decimal_of_its_width() {
    let floats = Floats {
        single: 0.1,
        double: 0.1,
        list: vec![1.0, 2.5],
    };
    assert_eq!(
        both_backends(&floats),
        r#"{"single":0.1,"double":0.1,"list":[1.0,2.5]}"#
    );
    assert_eq!(
        both_backends_with(&floats, Writing::WHOLE),
        r#"{"single":0.1,"double":0.1,"list":[1,2.5]}"#
    );
}

#[derive(Debug, Json)]
struct Tree {
    leaves: Vec<Leaf>,
    named: IndexMap<String, Leaf>,
}

#[derive(Debug, Json)]
struct Leaf {
    #[schema(rename = "minecraft:scale")]
    scale: f32,
}

#[test]
fn a_float_json_does_not_spell_is_refused_at_its_path() {
    let tree = Tree {
        leaves: vec![Leaf { scale: 1.0 }, Leaf { scale: f32::NAN }],
        named: IndexMap::new(),
    };
    let refused = refusal(&tree, Writing::REAL);
    assert_eq!(
        refused,
        ("leaves/1/minecraft:scale".to_owned(), Unrepresentable::NaN)
    );
    let tree = Tree {
        leaves: Vec::new(),
        named: [(
            "b".to_owned(),
            Leaf {
                scale: f32::INFINITY,
            },
        )]
        .into_iter()
        .collect(),
    };
    let refused = refusal(&tree, Writing::REAL);
    assert_eq!(
        refused,
        (
            "named/b/minecraft:scale".to_owned(),
            Unrepresentable::Infinity
        )
    );
}

#[derive(Debug, Json)]
struct Expressions {
    constant: Molang,
    whole: Molang,
    flag: Molang,
}

#[test]
fn a_molang_value_is_written_in_the_form_it_was_read() {
    // A constant as its token (a whole one without a fraction), under either
    // float rule.
    let expressions = Expressions {
        constant: Molang::Const(0.1),
        whole: Molang::Const(1.0),
        flag: Molang::Bool(true),
    };
    assert_eq!(
        both_backends(&expressions),
        r#"{"constant":0.1,"whole":1,"flag":true}"#
    );
    assert_eq!(
        both_backends_with(&expressions, Writing::WHOLE),
        r#"{"constant":0.1,"whole":1,"flag":true}"#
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
    assert_eq!(speed.speed(), 1.0);
    assert_eq!(
        <Speed as bedrock_addon_json::descriptor::Described>::DESCRIPTOR
            .fields()
            .len(),
        2
    );
}

// ---------------------------------------------------------------------------------------------
// The members of a flattened value, by hand

#[test]
fn a_struct_writes_its_members_into_an_object_its_owner_opened() {
    /// An owner that opens the object and writes a derived struct's members into it.
    struct Owner(Base);

    impl ToJson for Owner {
        fn write_to(&self, w: &mut bedrock_addon_json::Writer) -> Result<(), EncodeError> {
            w.begin_object()?;
            let mut object = Members::new(<Base as ToJsonMembers>::KEEPS_UNKNOWN);
            object.key(w, "own")?;
            w.bool(true)?;
            self.0.write_members(w, &mut object)?;
            object.finish(w, &[])?;
            w.end_object()
        }
    }

    const {
        assert!(!<Base as ToJsonMembers>::KEEPS_UNKNOWN);
        assert!(<Kept as ToJsonMembers>::KEEPS_UNKNOWN);
        assert!(<Wrapper<Kept> as ToJsonMembers>::KEEPS_UNKNOWN);
    }
    assert_eq!(new(&Owner(Base { a: 1, b: None })), r#"{"own":true,"a":1}"#);
}

// ---------------------------------------------------------------------------------------------
// Borrowing views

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

/// A name set declared through `macro_rules!`, whose `rename` literal reaches the derive wrapped
/// in an invisible group.
macro_rules! named_set {
    ($name:ident { $($variant:ident => $text:literal,)+ }) => {
        #[derive(Debug, Clone, Copy, Json)]
        #[repr(u8)]
        enum $name {
            $( #[schema(rename = $text)] $variant, )+
        }
    };
}

named_set!(Piece { Hair => "persona_hair", Hat => "persona_hat", });

#[test]
fn a_rename_literal_from_a_macro_rules_variable_names_the_variant() {
    assert_eq!(new(&Piece::Hair), r#""persona_hair""#);
    assert_eq!(new(&Piece::Hat), r#""persona_hat""#);
}
