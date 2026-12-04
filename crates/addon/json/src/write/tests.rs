//! The writer's exact bytes on the text backend, the value backend against it, and the leaf
//! impls.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use indexmap::IndexMap;

use super::*;
use crate::{Indent, JsonPath, Object};

fn compact<T: ToJson + ?Sized>(value: &T) -> String {
    to_text_with(value, WriteStyle::COMPACT, Writing::REAL).unwrap()
}

fn pretty<T: ToJson + ?Sized>(value: &T) -> String {
    to_text_with(value, WriteStyle::default(), Writing::REAL).unwrap()
}

fn whole<T: ToJson + ?Sized>(value: &T) -> String {
    to_text_with(value, WriteStyle::COMPACT, Writing::WHOLE).unwrap()
}

/// The refusal of `value`: its path as text and what it was.
fn refusal<T: ToJson + ?Sized>(value: &T) -> (String, Unrepresentable) {
    match to_text_with(value, WriteStyle::COMPACT, Writing::REAL) {
        Err(EncodeError::NotRepresentable { at, what }) => (at.to_string(), what),
        other => panic!("written: {other:?}"),
    }
}

/// A struct of named members, one of them absent, as a derive writes it.
struct Point {
    x: f32,
    label: Option<String>,
    tags: Vec<&'static str>,
}

impl ToJson for Point {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.begin_object()?;
        w.member("x", &self.x)?;
        w.member_opt("label", &self.label)?;
        w.member("tags", &self.tags)?;
        w.end_object()
    }
}

#[test]
fn to_text_is_the_default_style_with_real_floats() {
    let point = Point {
        x: 1.0,
        label: None,
        tags: vec!["a"],
    };
    assert_eq!(
        to_text(&point).unwrap(),
        "{\n  \"x\": 1.0,\n  \"tags\": [\n    \"a\"\n  ]\n}\n"
    );
    assert_eq!(to_text(&point).unwrap(), pretty(&point));
}

#[test]
fn the_default_style_indents_two_spaces_and_ends_with_a_newline() {
    let point = Point {
        x: 1.0,
        label: Some("a".into()),
        tags: vec!["t"],
    };
    assert_eq!(
        pretty(&point),
        "{\n  \"x\": 1.0,\n  \"label\": \"a\",\n  \"tags\": [\n    \"t\"\n  ]\n}\n"
    );
}

#[test]
fn a_tab_indents_a_level_and_compact_has_no_white_space() {
    let tabs = WriteStyle {
        indent: Indent::Tab,
        trailing_newline: false,
    };
    let list = vec![vec![1u8], vec![]];
    assert_eq!(
        to_text_with(&list, tabs, Writing::REAL).unwrap(),
        "[\n\t[\n\t\t1\n\t],\n\t[]\n]"
    );
    assert_eq!(compact(&list), "[[1],[]]");
    let four = WriteStyle {
        indent: Indent::Spaces(4),
        trailing_newline: true,
    };
    let mut map = IndexMap::new();
    map.insert("k", 1);
    assert_eq!(
        to_text_with(&map, four, Writing::REAL).unwrap(),
        "{\n    \"k\": 1\n}\n"
    );
}

#[test]
fn an_empty_object_or_array_is_written_on_its_line() {
    let empty: IndexMap<String, u8> = IndexMap::new();
    assert_eq!(pretty(&empty), "{}\n");
    assert_eq!(pretty(&Vec::<u8>::new()), "[]\n");
}

#[test]
fn an_absent_named_member_is_left_out_and_a_positional_none_is_null() {
    let point = Point {
        x: 0.5,
        label: None,
        tags: Vec::new(),
    };
    assert_eq!(compact(&point), r#"{"x":0.5,"tags":[]}"#);
    assert_eq!(compact(&vec![Some(1), None]), "[1,null]");
    let mut map = IndexMap::new();
    map.insert("a", None::<u8>);
    assert_eq!(compact(&map), r#"{"a":null}"#);
    assert_eq!(compact(&None::<u8>), "null");
}

#[test]
fn a_string_escapes_quotes_backslashes_and_control_characters_only() {
    assert_eq!(
        compact("a\"b\\c\n\r\t\u{8}\u{c}\u{1}\u{1f}\u{7f}é✓"),
        r#""a\"b\\c\n\r\t\b\f\u0001\u001f\u007fé✓""#
    );
    assert_eq!(compact(""), r#""""#);
    assert_eq!(compact(&'"'), r#""\"""#);
    let mut map = IndexMap::new();
    map.insert("k\"ey", 1);
    assert_eq!(compact(&map), r#"{"k\"ey":1}"#);
}

#[test]
fn an_f32_is_its_shortest_decimal_at_its_own_width() {
    assert_eq!(compact(&0.1_f32), "0.1");
    assert_eq!(compact(&1.0_f32), "1.0");
    assert_eq!(compact(&-0.0_f32), "-0.0");
    assert_eq!(compact(&1e-7_f32), "1e-7");
    assert_eq!(compact(&f32::MAX), "3.4028235e38");
    assert_eq!(compact(&16_777_217.0_f32), "16777216.0");
}

#[test]
fn an_f64_is_its_shortest_decimal() {
    assert_eq!(compact(&0.1_f64), "0.1");
    assert_eq!(compact(&1.0_f64), "1.0");
    assert_eq!(compact(&f64::from(0.1_f32)), "0.10000000149011612");
    assert_eq!(compact(&1e300_f64), "1e300");
}

#[test]
fn the_whole_float_rule_writes_a_whole_f32_as_an_integer() {
    assert_eq!(whole(&1.0_f32), "1");
    assert_eq!(whole(&-2.0_f32), "-2");
    assert_eq!(whole(&0.5_f32), "0.5");
    assert_eq!(whole(&-0.0_f32), "-0.0");
    assert_eq!(whole(&1e16_f32), "1e16");
    // The rule is an `f32`'s: an `f64` stays a real.
    assert_eq!(whole(&1.0_f64), "1.0");
}

#[test]
fn an_integer_is_its_digits() {
    assert_eq!(compact(&-5_i8), "-5");
    assert_eq!(compact(&u64::MAX), "18446744073709551615");
    assert_eq!(compact(&i64::MIN), "-9223372036854775808");
    assert_eq!(
        compact(&u128::MAX),
        "340282366920938463463374607431768211455"
    );
    assert_eq!(compact(&7_usize), "7");
    assert_eq!(compact(&-7_isize), "-7");
}

#[test]
fn a_float_json_does_not_spell_is_refused_at_its_path() {
    let point = Point {
        x: f32::NAN,
        label: None,
        tags: Vec::new(),
    };
    assert_eq!(refusal(&point), ("x".into(), Unrepresentable::NaN));
    assert_eq!(
        refusal(&vec![1.0, f64::INFINITY]),
        ("1".into(), Unrepresentable::Infinity)
    );
    let mut map = IndexMap::new();
    map.insert("a", vec![0.5_f32]);
    map.insert("b", vec![0.5, f32::NEG_INFINITY]);
    assert_eq!(
        refusal(&map),
        ("b/1".into(), Unrepresentable::NegativeInfinity)
    );
}

/// `levels` arrays around an integer.
fn nested(levels: usize) -> Value {
    let mut value = Value::from(1_i64);
    for _ in 0..levels {
        value = Value::Array(vec![value]);
    }
    value
}

#[test]
fn a_value_nested_to_the_limit_is_written_and_one_deeper_refused() {
    let text = compact(&nested(MAX_JSON_DEPTH));
    assert_eq!(text.len(), 2 * MAX_JSON_DEPTH + 1);
    let (at, what) = refusal(&nested(MAX_JSON_DEPTH + 1));
    assert_eq!(what, Unrepresentable::TooDeep);
    assert_eq!(at, vec!["0"; MAX_JSON_DEPTH].join("/"));
    assert!(matches!(
        to_value(&nested(MAX_JSON_DEPTH + 1), Writing::REAL),
        Err(EncodeError::NotRepresentable {
            what: Unrepresentable::TooDeep,
            ..
        })
    ));
}

#[test]
fn a_value_nested_to_the_limit_is_written_on_a_small_stack() {
    let written = std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(|| {
            let value = nested(MAX_JSON_DEPTH);
            to_text_with(&value, WriteStyle::default(), Writing::REAL).is_ok()
                && to_value(&value, Writing::REAL).is_ok()
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(written);
}

#[test]
fn a_failed_write_appends_nothing() {
    for kept in [Vec::new(), b"kept".to_vec()] {
        let mut out = kept.clone();
        let failed = write_text(
            &vec![1.0, f64::NAN],
            &mut out,
            WriteStyle::default(),
            Writing::REAL,
        );
        assert!(failed.is_err());
        assert_eq!(out, kept);
    }
    let mut out = b"kept ".to_vec();
    write_text(&1_u8, &mut out, WriteStyle::COMPACT, Writing::REAL).unwrap();
    assert_eq!(out, b"kept 1");
}

/// Events that make no single JSON value.
struct Broken(fn(&mut Writer) -> Result<(), EncodeError>);

impl ToJson for Broken {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        (self.0)(w)
    }
}

#[test]
fn events_that_make_no_value_are_refused() {
    let cases: [(&str, Broken); 6] = [
        ("nothing", Broken(|_| Ok(()))),
        ("two roots", Broken(|w| w.null().and_then(|()| w.null()))),
        (
            "an object left open",
            Broken(|w| w.begin_object().and_then(|()| w.key("a"))),
        ),
        (
            "a value without its key",
            Broken(|w| w.begin_object().and_then(|()| w.null())),
        ),
        (
            "a key without its value",
            Broken(|w| {
                w.begin_object()?;
                w.key("a")?;
                w.end_object()
            }),
        ),
        (
            "an array closed as an object",
            Broken(|w| w.begin_array().and_then(|()| w.end_object())),
        ),
    ];
    for (name, broken) in cases {
        for writer in [
            Writer::text(WriteStyle::COMPACT, Writing::REAL),
            Writer::value(Writing::REAL),
        ] {
            let mut w = writer;
            let refused = w.write(&broken).is_err() || w.into_text_or_value().is_err();
            assert!(refused, "{name}: written");
        }
    }
}

impl Writer {
    /// The writer's output whatever its backend, for the tests that run both.
    fn into_text_or_value(self) -> Result<(), EncodeError> {
        match self.backend {
            Backend::Text(_) => self.into_text().map(drop),
            Backend::Value(_) => self.into_value().map(drop),
        }
    }
}

#[test]
fn the_path_names_the_open_members_and_elements() {
    let mut w = Writer::text(WriteStyle::COMPACT, Writing::REAL);
    w.begin_object().unwrap();
    w.key("a/b").unwrap();
    w.begin_array().unwrap();
    w.null().unwrap();
    w.null().unwrap();
    let mut expected = JsonPath::new().child("a/b");
    expected.push_index(1);
    assert_eq!(w.path(), expected);
    assert_eq!(w.path().to_string(), "a~1b/1");
}

#[test]
fn the_path_of_the_next_value_counts_an_array_element_as_begun_and_changes_nothing() {
    let mut w = Writer::text(WriteStyle::COMPACT, Writing::REAL);
    w.begin_array().unwrap();
    w.null().unwrap();
    let mut next = JsonPath::new();
    next.push_index(1);
    assert_eq!(w.value_path(), next);
    // Asking changes no count: the path of the writer and the next one are the same again.
    assert_eq!(w.value_path(), next);
    let mut last = JsonPath::new();
    last.push_index(0);
    assert_eq!(w.path(), last);
    // A refusal is at the next value's path, and leaves the paths as they were.
    let Err(EncodeError::NotRepresentable { at, .. }) =
        Err::<(), _>(w.refuse(Unrepresentable::Unsupported))
    else {
        unreachable!()
    };
    assert_eq!(at, next);
    assert_eq!(w.path(), last);
}

/// A value written by both backends under a writing: its text and its `Value`.
type Both = Box<dyn Fn(Writing) -> Result<(String, Value), EncodeError>>;

/// Every leaf and shape the tests write, for the backends to agree on.
fn samples() -> Vec<(&'static str, Both)> {
    fn both<T: ToJson + 'static>(name: &'static str, value: T) -> (&'static str, Both) {
        (
            name,
            Box::new(move |writing| {
                Ok((
                    to_text_with(&value, WriteStyle::COMPACT, writing)?,
                    to_value(&value, writing)?,
                ))
            }),
        )
    }
    let mut object = Object::new();
    object.insert("real", Value::from(2.0_f64));
    object.insert("int", Value::from(2_i64));
    object.insert("big", Value::from(u64::MAX));
    object.insert("list", Value::Array(Vec::new()));
    let mut ordered = IndexMap::new();
    ordered.insert("z".to_owned(), 1.5_f32);
    ordered.insert("a".to_owned(), 3.0_f32);
    let mut sorted = BTreeMap::new();
    sorted.insert(Arc::<str>::from("b"), (1_u8, -0.0_f32, "x"));
    vec![
        both(
            "f32s",
            vec![
                0.1_f32,
                1.0,
                -0.0,
                1e-7,
                3.0e10,
                f32::MAX,
                f32::MIN_POSITIVE,
            ],
        ),
        both("f64s", vec![0.1_f64, 1.0, 1e300, -2.5]),
        both("ints", (i64::MIN, u64::MAX, -1_i128, 5_u128, 7_isize)),
        both(
            "strings",
            ("a\"\n", String::from("é"), 'c', Cow::<str>::Borrowed("cow")),
        ),
        both("options", vec![Some(()), None]),
        both("value", Value::from(object)),
        both("index map", ordered),
        both("btree map", sorted),
        both("boxed", Box::new([1_u16, 2])),
        both("bytes", bytes::Bytes::from_static(b"\x00\xff")),
        both(
            "uuid",
            uuid::Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef),
        ),
        both("path", std::path::PathBuf::from("a/b.json")),
        both(
            "point",
            Point {
                x: 0.3,
                label: Some("l".into()),
                tags: vec!["t"],
            },
        ),
    ]
}

#[test]
fn the_value_backend_writes_what_the_text_backend_spells() {
    for writing in [Writing::REAL, Writing::WHOLE] {
        for (name, write) in samples() {
            let (text, value) = write(writing).unwrap();
            assert_eq!(compact(&value), text, "{name} under {writing:?}");
        }
    }
}

#[test]
fn the_value_backend_keeps_the_int_and_real_tags() {
    let real = to_value(&1.0_f32, Writing::REAL).unwrap();
    assert!(real.as_number().unwrap().is_float());
    let integer = to_value(&1.0_f32, Writing::WHOLE).unwrap();
    assert!(integer.as_number().unwrap().is_integer());
    // The f64 an `f32`'s shortest decimal reads as, not the `f32` widened.
    let tenth = to_value(&0.1_f32, Writing::REAL).unwrap();
    assert_eq!(tenth.as_number().unwrap().as_f64(), 0.1);
    let wide = to_value(&u128::MAX, Writing::REAL).unwrap();
    assert!(wide.as_number().unwrap().is_float());
}

#[test]
fn a_leaf_of_std_and_the_crates_writes_its_json_form() {
    assert_eq!(compact(&()), "null");
    assert_eq!(compact(&true), "true");
    assert_eq!(compact(&(1_u8, "a", [false])), r#"[1,"a",[false]]"#);
    assert_eq!(compact(&bytes::Bytes::from_static(b"\x01\x02")), "[1,2]");
    assert_eq!(
        compact(&uuid::Uuid::from_u128(
            0x0123_4567_89ab_cdef_0123_4567_89ab_cdef
        )),
        r#""01234567-89ab-cdef-0123-456789abcdef""#
    );
    assert_eq!(compact(&std::path::PathBuf::from("a/b")), r#""a/b""#);
    assert_eq!(compact(&Arc::new(Box::new(5_u32))), "5");
    let mut sorted = BTreeMap::new();
    sorted.insert(String::from("b"), 2);
    sorted.insert(String::from("a"), 1);
    assert_eq!(compact(&sorted), r#"{"a":1,"b":2}"#);
    let set: indexmap::IndexSet<&str> = ["z", "a"].into_iter().collect();
    assert_eq!(compact(&set), r#"["z","a"]"#);
    let dynamic: &dyn ToJson = &7_u8;
    assert_eq!(compact(dynamic), "7");
}

#[test]
fn a_value_keeps_its_tags_and_refuses_a_real_that_is_not_finite() {
    let mut object = Object::new();
    object.insert("real", Value::from(1.0_f64));
    object.insert("int", Value::from(1_i64));
    object.insert("null", Value::NULL);
    assert_eq!(
        compact(&Value::from(object)),
        r#"{"real":1.0,"int":1,"null":null}"#
    );
    assert_eq!(
        refusal(&Value::from(f64::NAN)),
        (String::new(), Unrepresentable::NaN)
    );
}

#[test]
fn the_writing_is_the_impl_s_to_read() {
    struct Reads;
    impl ToJson for Reads {
        fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
            let floats = w.writing().floats;
            w.bool(floats == Floats::Whole)
        }
    }
    assert_eq!(compact(&Reads), "false");
    assert_eq!(whole(&Reads), "true");
}

/// A member written through `refused`, as `#[schema(write_with = refused)]` writes it.
struct Scratch {
    kept: u8,
    held: u8,
}

impl ToJson for Scratch {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.begin_object()?;
        w.member("kept", &self.kept)?;
        w.key("held")?;
        super::refused(&self.held, w)?;
        w.end_object()
    }
}

#[test]
fn refused_refuses_the_value_at_its_path() {
    let scratch = Scratch { kept: 1, held: 2 };
    assert_eq!(
        refusal(&scratch),
        ("held".to_owned(), Unrepresentable::Unsupported)
    );
    assert!(matches!(
        to_value(&scratch, Writing::REAL),
        Err(EncodeError::NotRepresentable {
            what: Unrepresentable::Unsupported,
            ..
        })
    ));
}
