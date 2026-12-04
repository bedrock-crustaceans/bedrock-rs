//! The writer over derived types and a document's unknown members: fields in declaration
//! order, unknown members after the known members of their object, and a value refused at the
//! JSON path of the member it could not write.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::write_json_with;
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{Json, Schema, read_document, read_value};
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::ToJson;
use bedrock_addon_json::Writing;
use bedrock_addon_json::parse::{Options, parse};
use bedrock_addon_json::{
    EncodeError, Indent, Value, WriteStyle, from_str_jsonc, to_text, write_text,
};
use bedrock_addon_json::{Extra, Unknown};
use indexmap::IndexMap;

const COMPACT: WriteStyle = WriteStyle {
    indent: Indent::Compact,
    trailing_newline: false,
};

fn compact<T: ToJson>(value: &T) -> String {
    let mut out = Vec::new();
    write_text(value, &mut out, COMPACT, Writing::REAL).unwrap();
    String::from_utf8(out).unwrap()
}

/// [`compact`] with a document's unknown members.
fn compact_with<T: ToJson>(value: &T, unknown: &Unknown) -> String {
    let mut out = Vec::new();
    let told = write_json_with(value, unknown, &mut out, COMPACT).unwrap();
    assert!(told.is_empty(), "{told:?}");
    String::from_utf8(out).unwrap()
}

fn at(keys: &[&str]) -> JsonPath {
    JsonPath::of_keys(keys)
}

#[test]
fn not_representable_names_the_member_by_its_json_path() {
    let mut nested = Nested::default();
    nested.points.push(Point::default());
    nested.points.push(Point::default());
    let mut unknown = Unknown::new();
    unknown.put(&at(&["points"]).index(1), "bad", Value::from(f64::NAN));
    let written = write_json_with(&nested, &unknown, &mut Vec::new(), COMPACT);
    match written {
        Err(EncodeError::NotRepresentable { at, .. }) => assert_eq!(at.to_string(), "points/1/bad"),
        other => panic!("{other:?}"),
    }
}

#[derive(Debug, PartialEq, Schema)]
struct Point {
    #[schema(default)]
    z: i32,
    #[schema(default, rename = "minecraft:x")]
    x: i32,
    label: Option<String>,
    #[schema(skip)]
    extra: Extra,
}

#[test]
fn the_default_style_indents_two_spaces_and_ends_with_a_newline() {
    let point = Point {
        z: 1,
        x: 2,
        ..Point::default()
    };
    assert_eq!(
        to_text(&point).unwrap(),
        "{\n  \"z\": 1,\n  \"minecraft:x\": 2\n}\n"
    );
}

#[test]
fn fields_are_written_in_declaration_order_and_none_is_omitted() {
    let point = Point {
        z: 3,
        x: -1,
        label: Some("a".into()),
        ..Point::default()
    };
    assert_eq!(compact(&point), r#"{"z":3,"minecraft:x":-1,"label":"a"}"#);
    let point = Point::default();
    assert_eq!(compact(&point), r#"{"z":0,"minecraft:x":0}"#);
}

#[test]
fn extra_members_follow_the_known_members_of_their_object() {
    let point = Point::default();
    let mut unknown = Unknown::new();
    unknown.put(&JsonPath::new(), "b_unknown", Value::from(1i64));
    unknown.put(&JsonPath::new(), "a_unknown", Value::from("s"));
    assert_eq!(
        compact_with(&point, &unknown),
        r#"{"z":0,"minecraft:x":0,"b_unknown":1,"a_unknown":"s"}"#
    );
}

#[derive(Debug, PartialEq, Schema)]
struct Nested {
    #[schema(default)]
    points: Vec<Point>,
    first: Option<Point>,
    #[schema(default)]
    map: IndexMap<String, u8>,
    #[schema(skip)]
    extra: Extra,
}

#[test]
fn extra_members_are_written_at_their_level() {
    let nested = Nested {
        points: vec![Point::default(), Point::default()],
        ..Nested::default()
    };
    let mut unknown = Unknown::new();
    unknown.put(&at(&["points"]).index(1), "deep", Value::TRUE);
    unknown.put(&JsonPath::new(), "top", Value::NULL);
    assert_eq!(
        compact_with(&nested, &unknown),
        r#"{"points":[{"z":0,"minecraft:x":0},{"z":0,"minecraft:x":0,"deep":true}],"map":{},"top":null}"#
    );
}

#[test]
fn f32_values_read_back_to_the_same_value() {
    let values: Vec<f32> = vec![
        0.1,
        1.0 / 3.0,
        f32::MAX,
        f32::MIN_POSITIVE,
        16_777_217.0,
        0.3,
    ];
    let text = compact(&values);
    let back: Vec<f32> = read_value(&from_str_jsonc(&text).unwrap()).unwrap();
    assert_eq!(back, values);
}

#[test]
fn empty_containers_stay_on_one_line() {
    let nested = Nested::default();
    assert_eq!(
        to_text(&nested).unwrap(),
        "{\n  \"points\": [],\n  \"map\": {}\n}\n"
    );
}

// A constant is written as the token an author writes, as a member, in a list and
// inside an `Option`; the widened text still reads as the same constant.
#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_molang_constant_is_written_as_its_shortest_token() {
    use molang::json::MolangValueRepr as Molang;
    #[derive(Json)]
    struct Fields {
        member: Molang,
        list: Vec<Molang>,
        maybe: Option<Molang>,
        flag: Molang,
    }
    assert_eq!(compact(&Molang::Const(0.1)), "0.1");
    assert_eq!(compact(&Molang::Const(1.0)), "1");
    assert_eq!(compact(&Molang::Const(-0.0)), "-0.0");
    let fields = Fields {
        member: Molang::Const(16.0),
        list: vec![Molang::Const(0.0), Molang::Const(2.5)],
        maybe: Some(Molang::Const(-1.0)),
        flag: Molang::Bool(true),
    };
    assert_eq!(
        compact(&fields),
        r#"{"member":16,"list":[0,2.5],"maybe":-1,"flag":true}"#
    );
    let back: Option<Molang> = read_value(&from_str_jsonc("0.10000000149011612").unwrap());
    assert!(matches!(back, Some(Molang::Const(x)) if x == 0.1));
}

#[test]
fn a_document_round_trips_by_value_with_its_unknown_members() {
    let text =
        r#"{ "points": [{ "z": 1, "q": [1.0], "minecraft:x": 2 }], "map": { "k": 7 }, "w": {} }"#;
    let parsed = parse(text, Options::default()).unwrap();
    let mut d = Diagnostics::default();
    let nested: Nested = {
        let mut read = Read::new(Reading::DOCUMENT, &mut d);
        read_document(&Node::parsed(&parsed, JsonPath::new()), &mut read).unwrap()
    };
    let written = compact_with(&nested, d.unknown());
    let again: Value = from_str_jsonc(&written).unwrap();
    assert_eq!(
        compact(&again),
        r#"{"points":[{"z":1,"minecraft:x":2,"q":[1.0]}],"map":{"k":7},"w":{}}"#
    );
}

#[derive(Debug, Json)]
#[schema(untagged)]
#[repr(u8)]
#[allow(dead_code)]
enum Untagged {
    Named {
        name: String,
        #[schema(skip)]
        extra: Extra,
    },
    Number(u8),
}

#[derive(Debug, Json)]
#[repr(u8)]
#[allow(dead_code)]
enum Tagged {
    Named {
        name: String,
        #[schema(skip)]
        extra: Extra,
    },
    Unit,
}

#[test]
fn extra_members_of_a_struct_variant_follow_its_fields() {
    let mut unknown = Unknown::new();
    unknown.put(&JsonPath::new(), "u", Value::from(1i64));
    let untagged = Untagged::Named {
        name: "a".into(),
        extra: Extra::default(),
    };
    assert_eq!(compact_with(&untagged, &unknown), r#"{"name":"a","u":1}"#);
    let tagged = vec![
        Tagged::Named {
            name: "b".into(),
            extra: Extra::default(),
        },
        Tagged::Unit,
    ];
    let mut unknown = Unknown::new();
    unknown.put(
        &JsonPath::new().index(0).child("Named"),
        "u",
        Value::from(1i64),
    );
    assert_eq!(
        compact_with(&tagged, &unknown),
        r#"[{"Named":{"name":"b","u":1}},"Unit"]"#
    );
}
