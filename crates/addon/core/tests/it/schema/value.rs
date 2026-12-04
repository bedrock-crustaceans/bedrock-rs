//! `schema::read_value` reads a typed struct from a `Value` the way a text is read: a missing
//! required member fails the struct, and a number in a Molang member is a constant.

use bedrock_addon_core::schema::{Schema, read_value};
use bedrock_addon_json::{Value, from_str_jsonc};

#[derive(Debug, Schema)]
struct Required {
    name: String,
    count: u32,
}

fn value(text: &str) -> Value {
    from_str_jsonc(text).unwrap()
}

#[test]
fn a_missing_required_member_fails_the_read() {
    assert!(read_value::<Required>(&value(r#"{ "name": "x" }"#)).is_none());
    let read = read_value::<Required>(&value(r#"{ "name": "x", "count": 3 }"#)).unwrap();
    assert_eq!((read.name.as_str(), read.count), ("x", 3));
}

#[derive(Debug, Schema)]
struct WithMolang {
    m: molang::json::MolangValueRepr,
}

#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn a_number_in_a_molang_member_is_a_constant() {
    let read: WithMolang = read_value(&value(r#"{ "m": 1.5 }"#)).unwrap();
    assert!(matches!(read.m, molang::json::MolangValueRepr::Const(x) if x == 1.5));
}
