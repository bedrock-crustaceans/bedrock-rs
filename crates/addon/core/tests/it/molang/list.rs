//! `MolangList`, the value-or-array Molang field: `Option<MolangList>` reads `null`
//! as no expression, a scalar as `One`, an array as `Many`, element by element.

use bedrock_addon_core::molang::{
    self, JsonType, Molang, MolangList, MolangSource, RawVersion, ReaderKind, ReprError,
};
use bedrock_addon_core::schema::read_value;
use bedrock_addon_json::Writing;
use bedrock_addon_json::{EncodeError, Indent, WriteStyle, from_str_jsonc, write_text};

/// `json` read as the field: `None` (outer) when the field refuses it.
#[allow(
    clippy::option_option,
    reason = "the outer `None` is a refusal, the inner one the field's absence"
)]
fn read(json: &str) -> Option<Option<MolangList>> {
    read_value::<Option<MolangList>>(&from_str_jsonc(json).unwrap())
}

fn list(json: &str) -> Option<MolangList> {
    read(json).unwrap()
}

/// `value` written on one line.
fn compact(value: &MolangList) -> Result<String, EncodeError> {
    let mut out = Vec::new();
    let style = WriteStyle {
        indent: Indent::Compact,
        trailing_newline: false,
    };
    write_text(value, &mut out, style, Writing::REAL)?;
    Ok(String::from_utf8(out).unwrap())
}

#[test]
fn a_null_list_is_no_expression() {
    assert_eq!(list("null"), None);
}

#[test]
fn a_scalar_list_is_one_value() {
    assert_eq!(list("1.5"), Some(MolangList::One(Molang::Const(1.5))));
    assert_eq!(list("true"), Some(MolangList::One(Molang::Bool(true))));
    assert_eq!(
        list(r#""q.x""#),
        Some(MolangList::One(Molang::Expr(
            MolangSource::string_without_context("q.x")
        )))
    );
}

#[test]
fn an_array_is_read_element_by_element() {
    assert_eq!(
        list(r#"[1, "v.x", [2, false], []]"#),
        Some(MolangList::Many(vec![
            MolangList::One(Molang::Const(1.0)),
            MolangList::One(Molang::Expr(MolangSource::string_without_context("v.x"))),
            MolangList::Many(vec![
                MolangList::One(Molang::Const(2.0)),
                MolangList::One(Molang::Bool(false)),
            ]),
            MolangList::Many(vec![]),
        ]))
    );
}

#[test]
fn a_list_writes_back_the_form_it_read() {
    for json in ["1.5", "true", r#""q.x""#, r#"[1.5,"v.x",[2.5,false],[]]"#] {
        let value = list(json).unwrap();
        assert_eq!(compact(&value).unwrap(), json);
    }
}

#[test]
fn a_list_refuses_objects_null_elements_and_non_finite_numbers() {
    for json in [
        r#"{"expression": "1", "version": 1}"#,
        "{}",
        "[1, null]",
        r#"[{"a": 1}]"#,
        "1e39",
        "[1e39]",
    ] {
        assert!(read(json).is_none(), "{json}");
    }
}

#[test]
fn a_list_with_a_non_finite_constant_is_not_written() {
    let value = MolangList::Many(vec![MolangList::One(Molang::Const(f32::NAN))]);
    assert!(compact(&value).is_err());
}

/// A scalar-or-array field read from a `Value` gives the same list as the typed read + pass 1.
#[test]
fn a_list_read_from_a_value_equals_the_typed_list() {
    for json in [
        "null",
        "1.5",
        "true",
        r#""v.x""#,
        r#"[1, "q.x", [2, false], []]"#,
    ] {
        let value = from_str_jsonc(json).unwrap();
        let read_result = molang::read_list(&value, RawVersion(9)).unwrap();
        let mut typed: Option<MolangList> = read_value(&from_str_jsonc(json).unwrap()).unwrap();
        if let Some(list) = &mut typed {
            molang::settle_list(list, RawVersion(9)).unwrap();
        }
        assert_eq!(read_result, typed, "{json}");
    }
    let nested = from_str_jsonc(r#"["v.x", ["q.y"]]"#).unwrap();
    assert_eq!(
        molang::read_list(&nested, RawVersion(9)).unwrap(),
        Some(MolangList::Many(vec![
            MolangList::One(Molang::Expr(MolangSource::string("v.x", 9))),
            MolangList::Many(vec![MolangList::One(Molang::Expr(MolangSource::string(
                "q.y", 9
            )))]),
        ]))
    );
}

#[test]
fn read_list_refuses_objects_and_null_elements() {
    for (json, found) in [
        (r#"{"expression": "1", "version": 1}"#, JsonType::Object),
        (r#"[1, {"a": 1}]"#, JsonType::Object),
        ("[1, null]", JsonType::Null),
    ] {
        let value = from_str_jsonc(json).unwrap();
        assert_eq!(
            molang::read_list(&value, RawVersion(9)),
            Err(ReprError::UnsupportedType {
                reader: ReaderKind::ScalarOrArray,
                found
            }),
            "{json}"
        );
    }
}
