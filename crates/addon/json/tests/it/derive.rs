//! `#[derive(Json)]` through the crate's `derive` feature, with this crate the only add-on crate
//! in scope: the emitted code names `::bedrock_addon_json` alone.
#![allow(
    dead_code,
    reason = "the types exist to be written, their fields are not read"
)]

use bedrock_addon_json::{
    Json, ToJson, Value, WriteStyle, Writing, descriptor_of, to_text_with, to_value,
};

/// What the derived writer writes of `value`, on one line.
fn compact<T: ToJson>(value: &T) -> String {
    to_text_with(value, WriteStyle::COMPACT, Writing::REAL)
        .expect("the derived writer writes the value")
}

#[derive(Json)]
#[schema(rename_all = "camelCase")]
struct Point {
    x_axis: i32,
    #[schema(rename = "label")]
    name: Option<String>,
}

#[derive(Json)]
#[schema(tag = "kind", rename_all = "snake_case")]
#[repr(u8)]
enum Shape {
    Unit,
    Circle { radius: f32 },
}

#[test]
fn a_struct_derives_its_writer_with_only_the_json_crate_in_scope() {
    let point = Point {
        x_axis: 3,
        name: Some("a".into()),
    };
    assert_eq!(compact(&point), r#"{"xAxis":3,"label":"a"}"#);
    assert_eq!(
        compact(&Point {
            x_axis: 0,
            name: None
        }),
        r#"{"xAxis":0}"#,
        "an absent option is left out"
    );
}

#[test]
fn an_internally_tagged_enum_derives_its_writer_with_only_the_json_crate_in_scope() {
    assert_eq!(compact(&Shape::Unit), r#"{"kind":"unit"}"#);
    assert_eq!(
        compact(&Shape::Circle { radius: 1.5 }),
        r#"{"kind":"circle","radius":1.5}"#
    );
}

#[test]
fn the_value_backend_agrees_with_the_text_of_a_derived_type() {
    let shape = Shape::Circle { radius: 2.0 };
    let built = to_value(&shape, Writing::REAL).expect("the derived writer builds the value");
    assert_eq!(compact(&built), compact(&shape));
    assert!(matches!(built, Value::Object(_)));
}

#[test]
fn a_derived_type_describes_its_wire_shape() {
    // `Described` is emitted beside `ToJson`.
    let descriptor = descriptor_of::<Point>();
    assert!(
        descriptor.name.ends_with("Point"),
        "named {}",
        descriptor.name
    );
    assert!(descriptor_of::<Shape>().name.ends_with("Shape"));
}
