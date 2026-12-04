//! The typed reader over the texts the game's jsoncpp reader and the crate's text reader read
//! differently (the text reader's half is `bedrock_addon_json`'s): what a typed target makes of
//! each, over the JSON crate's fixtures.

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity, codes};
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{FromJson, Schema, read_document, read_value};
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Value;
use bedrock_addon_json::parse::{Fault, Options, parse};
use bedrock_addon_test_support::fixture;
use indexmap::IndexMap;

/// The text of the JSON crate's fixture `name`.
fn text(name: &str) -> String {
    let path = fixture::of("json").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn value(text: &str) -> Result<Value, Fault> {
    parse(text, Options::default()).map(|parsed| parsed.value)
}

/// The first error the read of `text` as `T` under `reading` tells: its code and path.
fn refusal<T: FromJson>(text: &str, reading: Reading) -> Option<(Code, String)> {
    let parsed = parse(text, Options::default()).ok()?;
    let mut d = Diagnostics::default();
    {
        let mut read = Read::new(reading, &mut d);
        let _ = read_document::<T>(&Node::parsed(&parsed, JsonPath::new()), &mut read);
    }
    d.iter()
        .find(|f| f.severity >= Severity::Error)
        .map(|f| (f.code.clone(), f.location.json_path.to_string()))
}

/// `text` read as `T` under `reading`: the value when no error was told.
fn typed<T: FromJson>(text: &str, reading: Reading) -> Option<T> {
    let parsed = parse(text, Options::default()).ok()?;
    let mut d = Diagnostics::default();
    let value = {
        let mut read = Read::new(reading, &mut d);
        read_document::<T>(&Node::parsed(&parsed, JsonPath::new()), &mut read)
    };
    value.filter(|_| !d.iter().any(|f| f.severity >= Severity::Error))
}

#[derive(Debug, Schema)]
struct One {
    a: u32,
}

// --- duplicate key --------------------------------------------------------------------------

#[test]
fn a_duplicate_key_in_a_map_keeps_the_last_value_at_the_first_position() {
    let map: IndexMap<String, u32> =
        read_value(&value(&text("duplicate_key.json")).unwrap()).unwrap();
    assert_eq!(
        map.into_iter().collect::<Vec<_>>(),
        [("a".to_owned(), 3), ("b".to_owned(), 2)]
    );
}

// --- content after the root -----------------------------------------------------------------

#[test]
fn a_typed_read_ignores_content_after_the_root() {
    let typed: One = typed(&text("trailing_content.json"), Reading::DOCUMENT).unwrap();
    assert_eq!(typed.a, 1);
}

// --- integer above u64::MAX or below i64::MIN -----------------------------------------------

#[test]
fn an_integer_outside_64_bits_is_a_float_in_a_typed_f64() {
    let parsed: Vec<f64> = read_value(&value(&text("big_integer.json")).unwrap()).unwrap();
    assert_eq!(
        parsed,
        [18_446_744_073_709_551_616.0, -9_223_372_036_854_775_809.0]
    );
}

// --- 1e999, 1e39 into f32 -------------------------------------------------------------------

#[derive(Debug, Schema)]
struct Floats {
    big: f32,
    huge: f32,
}

#[test]
fn an_out_of_range_real_into_f32_is_infinity_without_an_error() {
    // The plain reading reads it as the infinity it is (an information, no error).
    let parsed: Floats = typed(&text("float_overflow.json"), Reading::OWN).unwrap();
    assert_eq!(parsed.big, f32::INFINITY);
    assert_eq!(parsed.huge, f32::INFINITY);
}

// --- object member order ---------------------------------------------------------------------

#[test]
fn a_typed_map_keeps_its_members_in_document_order() {
    let text = text("member_order.json");
    let map: IndexMap<String, u32> = read_value(&value(&text).unwrap()).unwrap();
    assert_eq!(map.keys().collect::<Vec<_>>(), ["b", "a", "c"]);
}

// --- typed coercions ---------------------------------------------------------------------------

#[test]
fn a_fraction_into_an_integer_a_bool_into_a_string_and_a_scalar_into_a_list_are_rejected() {
    #[derive(Debug, Schema)]
    struct S {
        s: String,
    }
    #[derive(Debug, Schema)]
    struct B {
        b: bool,
    }
    #[derive(Debug, Schema)]
    struct L {
        l: Vec<u32>,
    }
    let strict = Reading::DOCUMENT.strict();
    for (refused, at) in [
        (refusal::<One>(r#"{ "a": 1.5 }"#, strict), "a"),
        (refusal::<S>(r#"{ "s": true }"#, strict), "s"),
        (refusal::<B>(r#"{ "b": 1 }"#, strict), "b"),
        (refusal::<L>(r#"{ "l": 1 }"#, strict), "l"),
    ] {
        assert_eq!(
            refused,
            Some((Code::from(&codes::INVALID_TYPE), at.to_owned()))
        );
    }
}
