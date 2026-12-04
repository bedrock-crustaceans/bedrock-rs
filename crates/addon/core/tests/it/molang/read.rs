//! Reading Molang fields: the reader matrix and the typed-read
//! cases of molang `tests/serialised_forms.rs`, copied as a table into
//! `tests/fixtures/molang/reader_matrix.json`, run three ways that must agree:
//!
//! 1. molang's `MolangValueRepr::read` on the `JsonScalar` the row gives;
//! 2. the crate's `molang::read` on the `bedrock_addon_json::Value` the crate parses from the row's text;
//! 3. the crate's typed reader reading the field from the text (`Molang`, or
//!    `Option<MolangList>` for the scalar-or-array reader), then pass 1 (reader check and
//!    context version).
//!
//! Way 2 differs from way 1 in one thing: a number beyond `f32` is the largest finite float, not
//! the infinity. The typed path is narrower where the crate says so: a number not finite as an
//! `f32` is rejected under every reader, marked `"typed": "narrower"`.

use bedrock_addon_core::diagnostic::codes;
use std::sync::Arc;

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_core::molang::{
    self, JsonScalar, JsonType, Molang, MolangList, MolangSource, OtherJson, RawVersion, ReadField,
    ReaderKind, ReprError,
};
use bedrock_addon_core::read::{Node, Profile, Read};
use bedrock_addon_core::schema::{FromJson, Schema, read_document};
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::parse::{Options, parse};
use bedrock_addon_json::{Value, from_str_jsonc};

const READERS: [(&str, ReaderKind); 5] = [
    ("strict", ReaderKind::StrictVersioned),
    ("lenient", ReaderKind::LenientVersioned),
    ("biome", ReaderKind::BiomeHeightRange),
    ("list", ReaderKind::ScalarOrArray),
    ("schema", ReaderKind::SchemaValidated),
];

fn reader_matrix() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/molang/reader_matrix.json"
    );
    let text = std::fs::read_to_string(path).expect("the reader matrix fixture");
    from_str_jsonc(&text).expect("the fixture is JSON")
}

fn text(value: &Value) -> &str {
    value.as_str().expect("a string")
}

fn items(value: &Value) -> Vec<&Value> {
    value.as_array().expect("an array").iter().collect()
}

/// A number column: a JSON number, or one of the names JSON cannot hold.
fn number(value: &Value) -> f64 {
    if let Some(number) = value.as_number() {
        return number.as_f64();
    }
    match text(value) {
        "-0.0" => -0.0,
        "NaN" => f64::NAN,
        "inf" => f64::INFINITY,
        "-inf" => f64::NEG_INFINITY,
        "f32::MAX" => f64::from(f32::MAX),
        "f32::MIN" => f64::from(f32::MIN),
        other => panic!("not a number name: {other}"),
    }
}

fn raw(value: &Value) -> RawVersion {
    let raw = value.as_i64().expect("a version");
    RawVersion(i16::try_from(raw).expect("an i16 version"))
}

fn json_type(name: &str) -> JsonType {
    match name {
        "null" => JsonType::Null,
        "bool" => JsonType::Bool,
        "number" => JsonType::Number,
        "string" => JsonType::String,
        "array" => JsonType::Array,
        "object" => JsonType::Object,
        other => panic!("not a JSON type: {other}"),
    }
}

/// The row's `scalar` column: what a caller hands the crate's reader.
fn scalar(column: &Value) -> JsonScalar {
    let parts = items(column);
    match text(parts[0]) {
        "number" => JsonScalar::Number(number(parts[1])),
        "bool" => JsonScalar::Bool(parts[1].as_bool().expect("a bool")),
        "string" => JsonScalar::String(Arc::from(text(parts[1]))),
        "object" => JsonScalar::Object {
            expression: Arc::from(text(parts[1])),
            version: raw(parts[2]),
        },
        "null" => JsonScalar::Other(OtherJson::Null),
        "array" => JsonScalar::Other(OtherJson::Array),
        "other_object" => JsonScalar::Other(OtherJson::Object),
        other => panic!("not a scalar kind: {other}"),
    }
}

/// The expected result of one reader.
#[allow(clippy::cast_possible_truncation)]
fn expected(column: &Value, reader: ReaderKind) -> Result<ReadField, ReprError> {
    let parts = items(column);
    let value = |value: Molang| Ok(ReadField::Value(value));
    match text(parts[0]) {
        "const" => value(Molang::Const(number(parts[1]) as f32)),
        "bool" => value(Molang::Bool(parts[1].as_bool().expect("a bool"))),
        "string" => value(Molang::Expr(MolangSource::string(
            text(parts[1]),
            raw(parts[2]),
        ))),
        "object" => value(Molang::Expr(MolangSource::object(
            text(parts[1]),
            raw(parts[2]),
        ))),
        "no_expression" => Ok(ReadField::NoExpression),
        "expression_array" => Ok(ReadField::ExpressionArray),
        "unsupported" => Err(ReprError::UnsupportedType {
            reader,
            found: json_type(text(parts[1])),
        }),
        "out_of_range" => Err(ReprError::NumberOutOfRange { value: 0.0 }),
        other => panic!("not a result kind: {other}"),
    }
}

/// Equality with `f32` bits for constants (so `-0.0` and NaN compare) and any number for an
/// out-of-range error (the row does not repeat the input).
fn same(left: &Result<ReadField, ReprError>, right: &Result<ReadField, ReprError>) -> bool {
    match (left, right) {
        (Ok(ReadField::Value(Molang::Const(a))), Ok(ReadField::Value(Molang::Const(b)))) => {
            a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
        }
        (Err(ReprError::NumberOutOfRange { .. }), Err(ReprError::NumberOutOfRange { .. })) => true,
        _ => left == right,
    }
}

#[derive(Schema)]
struct ValueField {
    field: Molang,
}

#[derive(Debug, PartialEq, Schema)]
struct ListField {
    field: Option<MolangList>,
}

/// `text` read as `T` by a typed read (the first failure stops it): the value, or the code of
/// its first error.
fn typed_read<T: FromJson>(text: &str) -> Result<T, Code> {
    let parsed = parse(text, Options::default()).expect("JSON");
    let mut d = Diagnostics::default();
    let value = {
        let mut read = Read::new(Reading::OWN, &mut d).profile(Profile::FIRST_FAILURE);
        read_document::<T>(&Node::parsed(&parsed, JsonPath::new()), &mut read)
    };
    match (value, d.iter().find(|f| f.severity >= Severity::Error)) {
        (Some(value), None) => Ok(value),
        (_, Some(error)) => Err(error.code.clone()),
        (None, None) => panic!("`{text}` failed and told nothing"),
    }
}

/// An object that lacks `expression` or `version`.
fn lacks_an_object_form_member(value: &Value) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.get("expression").is_none() || object.get("version").is_none())
}

/// The code a reader error becomes (the crate's Molang detail mapping).
fn reader_code(error: &ReprError) -> Code {
    match error {
        ReprError::NumberOutOfRange { .. } => Code::from(&codes::INVALID_VALUE),
        _ => Code::from(&codes::INVALID_TYPE),
    }
}

/// Path 3 for one reader: the typed field (a member of a struct, as in a version struct) from
/// the text, then pass 1; `Err` with the code of the typed read's rejection.
fn typed(
    json: &str,
    reader: ReaderKind,
    context: RawVersion,
) -> Result<Result<ReadField, ReprError>, Box<Code>> {
    let text = format!(r#"{{"field": {json}}}"#);
    if reader == ReaderKind::ScalarOrArray {
        let mut list = typed_read::<ListField>(&text).map_err(Box::new)?.field;
        return Ok(match &mut list {
            None => Ok(ReadField::NoExpression),
            Some(list @ MolangList::Many(_)) => {
                molang::settle_list(list, context).map(|()| ReadField::ExpressionArray)
            }
            Some(list) => molang::settle_list(list, context).map(|()| match list {
                MolangList::One(value) => ReadField::Value(value.clone()),
                MolangList::Many(_) => ReadField::ExpressionArray,
            }),
        });
    }
    let mut value = typed_read::<ValueField>(&text).map_err(Box::new)?.field;
    Ok(molang::settle(&mut value, reader, context).map(|()| ReadField::Value(value)))
}

#[test]
fn the_reader_matrix_agrees_three_ways() {
    let matrix = reader_matrix();
    let rows = items(matrix.as_object().unwrap().get("rows").unwrap());
    assert_eq!(rows.len(), 58, "the fixture's row count");
    let mut failures = Vec::new();
    for row in rows {
        let row = row.as_object().unwrap();
        let case = text(row.get("case").unwrap());
        let context = raw(row.get("context").unwrap());
        let input = scalar(row.get("scalar").unwrap());
        let json = row.get("json").and_then(Value::as_str);
        let narrower = row.get("typed").is_some_and(|f| text(f) == "narrower");
        let expect = row.get("expect").unwrap().as_object().unwrap();
        for (name, reader) in READERS {
            let want = expected(expect.get(name).unwrap(), reader);
            let repr_result =
                molang::molang::json::MolangValueRepr::read(input.clone(), reader, context);
            if !same(&repr_result, &want) {
                failures.push(format!(
                    "{case} [{name}] crate: {repr_result:?}, want {want:?}"
                ));
            }
            let Some(json) = json else { continue };
            let value = from_str_jsonc(json).unwrap();
            let read_result = molang::read(&value, reader, context);
            // The crate's reader gives a number beyond `f32` as the largest finite float, where
            // molang's `MolangValueRepr::read` gives the infinity.
            let want_read = match &want {
                Ok(ReadField::Value(Molang::Const(x))) if x.is_infinite() => {
                    Ok(ReadField::Value(Molang::Const(f32::MAX.copysign(*x))))
                }
                want => want.clone(),
            };
            if !same(&read_result, &want_read) {
                failures.push(format!(
                    "{case} [{name}] molang::read: {read_result:?}, want {want:?}"
                ));
            }
            let typed_read = typed(json, reader, context);
            let invalid_type = Code::from(&codes::INVALID_TYPE);
            match (&typed_read, &want) {
                // The typed read refuses a number not finite as an `f32` through molang's proxy,
                // which the crate maps to `InvalidType`; the strict reader on a `Value` says
                // `InvalidValue`.
                (Err(code), Err(ReprError::NumberOutOfRange { .. })) if **code == invalid_type => {}
                // An object without `expression` or `version` misses a member of molang's
                // object-form struct (`MissingRequiredField`); on a `Value` it is just not the
                // object form (`InvalidType`).
                (Err(code), Err(_))
                    if **code == (Code::from(&codes::MISSING_REQUIRED_FIELD))
                        && lacks_an_object_form_member(&value) => {}
                (Err(code), Err(error)) if **code == reader_code(error) => {}
                (Err(code), Ok(_)) if narrower && **code == invalid_type => {}
                (Err(code), _) => failures.push(format!(
                    "{case} [{name}] the typed read rejects as {code:?}, want {want:?}"
                )),
                (Ok(_), Ok(_)) if narrower => {
                    failures.push(format!(
                        "{case} [{name}] the typed read accepts a row marked narrower"
                    ));
                }
                (Ok(got), _) if !same(got, &want) => {
                    failures.push(format!(
                        "{case} [{name}] typed read + pass 1: {got:?}, want {want:?}"
                    ));
                }
                (Ok(_), _) => {}
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} disagreements:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The context version the clamping tests read at.
const ANY_CONTEXT: RawVersion = RawVersion(-1);

/// Numbers whose nearest `f32` is an infinity, each with the largest finite float of its sign.
const BEYOND_F32: [(&str, f32); 6] = [
    ("1e39", f32::MAX),
    ("-1e39", f32::MIN),
    ("1e999", f32::MAX),
    ("-1e999", f32::MIN),
    // The first double whose nearest float is the infinity, and 2^128 as an integer token.
    ("3.4028235677973366e38", f32::MAX),
    ("340282366920938463463374607431768211456", f32::MAX),
];

/// The strict reader refuses a number whose nearest `f32` is an infinity, as molang does.
#[test]
fn the_strict_reader_refuses_a_number_beyond_f32() {
    let reader = ReaderKind::StrictVersioned;
    for (json, _) in BEYOND_F32 {
        let value = bedrock_addon_json::from_str(json).unwrap();
        let read = molang::read(&value, reader, ANY_CONTEXT);
        let finite = molang::read_finite(molang::json_scalar(&value), reader, ANY_CONTEXT);
        assert!(
            matches!(read, Err(ReprError::NumberOutOfRange { .. })),
            "{json}: {read:?}"
        );
        assert!(
            matches!(finite, Err(ReprError::NumberOutOfRange { .. })),
            "{json}: {finite:?}"
        );
    }
}

/// A number whose nearest `f32` is an infinity is read as the largest finite float of its sign
/// under every reader but the strict one; the caller is told, so that it can say so once.
#[test]
fn a_number_beyond_f32_is_read_as_the_largest_finite_float() {
    let context = ANY_CONTEXT;
    for (json, limit) in BEYOND_F32 {
        let value = bedrock_addon_json::from_str(json).unwrap();
        for (name, reader) in READERS {
            if reader == ReaderKind::StrictVersioned {
                continue;
            }
            let scalar = molang::json_scalar(&value);
            let read = molang::read(&value, reader, context);
            let finite = molang::read_finite(scalar, reader, context);
            let want = ReadField::Value(Molang::Const(limit));
            assert!(
                same(&read, &Ok(want.clone())),
                "{json} [{name}]: read gives {read:?}"
            );
            let (field, clamped) = finite.unwrap();
            assert!(same(&Ok(field), &Ok(want)), "{json} [{name}]");
            assert!(clamped, "{json} [{name}]: the caller is told");
        }
    }
}

/// The largest float itself, and a number within it, are not clamped.
#[test]
fn a_number_within_f32_is_not_clamped() {
    let context = ANY_CONTEXT;
    for json in [
        "3.4028235e38",
        "-3.4028235e38",
        "3.4028234663852886e38",
        "1e38",
        "0",
        "-2.5",
    ] {
        let value = bedrock_addon_json::from_str(json).unwrap();
        for (name, reader) in READERS {
            // The strict reader is molang's, unchanged: it refuses the shortest text of the
            // largest float, which as a double is a little above it.
            if reader == ReaderKind::StrictVersioned {
                continue;
            }
            let (field, clamped) =
                molang::read_finite(molang::json_scalar(&value), reader, context).unwrap();
            assert!(!clamped, "{json} [{name}]");
            #[allow(clippy::cast_possible_truncation)]
            let narrow = json.parse::<f64>().unwrap() as f32;
            assert!(
                same(&Ok(field), &Ok(ReadField::Value(Molang::Const(narrow)))),
                "{json} [{name}]"
            );
        }
    }
}

/// A list read from a value clamps each element alike, and what was read is written.
#[test]
fn a_list_read_from_a_value_clamps_each_element_beyond_f32() {
    let value = bedrock_addon_json::from_str("[1e39, [-1e999, 2]]").unwrap();
    let list = molang::read_list(&value, ANY_CONTEXT).unwrap().unwrap();
    assert_eq!(
        list,
        MolangList::Many(vec![
            MolangList::One(Molang::Const(f32::MAX)),
            MolangList::Many(vec![
                MolangList::One(Molang::Const(f32::MIN)),
                MolangList::One(Molang::Const(2.0)),
            ]),
        ])
    );
    assert!(molang::write_list(&list).is_ok());
}
