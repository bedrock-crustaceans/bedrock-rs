//! `write_json_with` and `write_json_with_precedence`, the document-level writers, over a
//! `Value` and a table of unknown members: where the members land, what is told, and what a
//! failed write leaves behind.

use bedrock_addon_core::document::{write_json_with, write_json_with_precedence};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Unknown;
use bedrock_addon_json::{Indent, Precedence, Value, WriteStyle, from_str_jsonc};

const STYLES: [WriteStyle; 2] = [
    WriteStyle {
        indent: Indent::Compact,
        trailing_newline: false,
    },
    WriteStyle {
        indent: Indent::Spaces(2),
        trailing_newline: true,
    },
];

fn document() -> Value {
    from_str_jsonc(r#"{"name":"t","leaves":[{"z":1},{"z":2}],"named":{"b":{"z":3.0}},"n":null}"#)
        .unwrap()
}

fn path(keys: &[&str]) -> JsonPath {
    JsonPath::of_keys(keys)
}

#[test]
fn an_empty_table_writes_the_value() {
    let mut written = Vec::new();
    let told = write_json_with(&document(), &Unknown::new(), &mut written, STYLES[0]).unwrap();
    assert!(told.is_empty());
    assert_eq!(
        String::from_utf8(written).unwrap(),
        r#"{"name":"t","leaves":[{"z":1},{"z":2}],"named":{"b":{"z":3.0}},"n":null}"#
    );
}

#[test]
fn each_object_has_its_unknown_members_after_its_known_ones() {
    let mut unknown = Unknown::new();
    unknown.put(&JsonPath::new(), "root_a", Value::from(1i64));
    unknown.put(&JsonPath::new(), "root_b", Value::from("x"));
    unknown.put(&path(&["leaves"]).index(1), "q", Value::from(true));
    unknown.put(&path(&["named", "b"]), "m", Value::from(5i64));
    unknown.put(&path(&["named", "b"]), "r", Value::from(1.5f64));
    let mut written = Vec::new();
    write_json_with(&document(), &unknown, &mut written, STYLES[0]).unwrap();
    assert_eq!(
        String::from_utf8(written).unwrap(),
        concat!(
            r#"{"name":"t","leaves":[{"z":1},{"z":2,"q":true}],"#,
            r#""named":{"b":{"z":3.0,"m":5,"r":1.5}},"n":null,"root_a":1,"root_b":"x"}"#
        )
    );
}

#[test]
fn a_row_whose_object_is_gone_is_left_out_and_told() {
    let mut unknown = Unknown::new();
    unknown.put(&path(&["leaves"]).index(5), "q", Value::from(1i64));
    unknown.put(&path(&["name"]), "not_an_object", Value::from(1i64));
    let mut written = Vec::new();
    let told = write_json_with(&document(), &unknown, &mut written, STYLES[0]).unwrap();
    assert_eq!(told.len(), 2);
}

#[test]
fn a_row_of_a_key_the_object_holds_is_decided_by_the_precedence() {
    let mut unknown = Unknown::new();
    unknown.put(&JsonPath::new(), "name", Value::from("again"));
    let (mut wins, mut loses) = (Vec::new(), Vec::new());
    let style = STYLES[0];
    write_json_with_precedence(
        &document(),
        &unknown,
        Precedence::UnknownWins,
        &mut wins,
        style,
    )
    .unwrap();
    write_json_with_precedence(
        &document(),
        &unknown,
        Precedence::KnownWins,
        &mut loses,
        style,
    )
    .unwrap();
    assert!(
        String::from_utf8(wins)
            .unwrap()
            .starts_with(r#"{"name":"again","#)
    );
    assert!(
        String::from_utf8(loses)
            .unwrap()
            .starts_with(r#"{"name":"t","#)
    );
}

#[test]
fn a_failed_write_appends_nothing() {
    let mut unknown = Unknown::new();
    unknown.put(&JsonPath::new(), "x", Value::from(f64::NAN));
    let mut out = b"kept".to_vec();
    assert!(write_json_with(&document(), &unknown, &mut out, STYLES[0]).is_err());
    assert_eq!(out, b"kept");
}
