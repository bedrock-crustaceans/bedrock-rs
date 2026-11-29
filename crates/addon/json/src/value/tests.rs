use std::hash::{DefaultHasher, Hash, Hasher};

use super::{JsonType, Number, Object, Value};
use crate::json;

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn number(value: impl Into<Number>) -> Number {
    value.into()
}

/// `{"a": 1, "b": 2}` built in the order given.
fn ab_object(order: &[&str]) -> Object {
    order
        .iter()
        .map(|&key| (key, if key == "a" { 1 } else { 2 }))
        .collect()
}

#[test]
fn an_object_keeps_its_members_in_insertion_order() {
    let object = ab_object(&["b", "a"]).with("c", 3);
    let keys: Vec<&str> = object.keys().map(String::as_str).collect();
    assert_eq!(keys, ["b", "a", "c"]);
}

#[test]
fn inserting_a_held_key_replaces_the_value_in_its_place() {
    let mut object = ab_object(&["a", "b"]);
    let old = object.insert("a", "again");
    assert_eq!(old, Some(Value::from(1)));
    let members: Vec<(&str, &Value)> = object.iter().map(|(k, v)| (k.as_str(), v)).collect();
    assert_eq!(
        members,
        [("a", &Value::from("again")), ("b", &Value::from(2))]
    );
}

#[test]
fn removing_a_member_keeps_the_order_of_the_rest() {
    let mut object: Object = ["a", "b", "c", "d"].iter().map(|&k| (k, 0)).collect();
    assert_eq!(object.remove("b"), Some(Value::from(0)));
    assert_eq!(object.remove("b"), None);
    let keys: Vec<&str> = object.keys().map(String::as_str).collect();
    assert_eq!(keys, ["a", "c", "d"]);
}

#[test]
fn objects_are_equal_and_hash_alike_in_any_order() {
    let ab = ab_object(&["a", "b"]);
    let ba = ab_object(&["b", "a"]);
    assert_eq!(ab, ba);
    assert_eq!(hash_of(&ab), hash_of(&ba));
    assert_ne!(ab, ab_object(&["a"]));
    assert_ne!(ab.clone().with("a", 9), ba);
}

#[test]
fn an_unsigned_integer_that_fits_is_held_signed() {
    let small = number(5_u64);
    assert_eq!(small, number(5_i64));
    assert_eq!(hash_of(&small), hash_of(&number(5_i64)));
    assert_eq!(number(u64::MAX).as_u64(), Some(u64::MAX));
    assert_eq!(number(u64::MAX).as_i64(), None);
    assert_ne!(number(u64::MAX), number(-1_i64));
}

#[test]
fn the_int_and_real_tags_are_kept_and_equal_by_value() {
    let int = number(1_i64);
    let real = number(1.0_f64);
    assert!(int.is_integer() && !int.is_float());
    assert!(real.is_float() && !real.is_integer());
    assert_eq!(int, real, "1 == 1.0");
    assert_eq!(hash_of(&int), hash_of(&real));
    assert_ne!(number(1_i64), number(1.5_f64));
    assert_eq!(format!("{int:?} {real:?} {:?}", number(1.5_f64)), "1 1 1.5");
}

#[test]
fn nan_is_equal_to_nothing() {
    let nan = Value::from(f64::NAN);
    assert_ne!(nan, nan.clone());
    assert_ne!(nan, Value::from(0));
}

#[test]
fn a_whole_real_converts_to_the_integer_it_is_exactly() {
    assert_eq!(number(2.0_f64).as_i64(), Some(2));
    assert_eq!(number(2.5_f64).as_i64(), None);
    assert_eq!(number(-2.0_f64).as_u64(), None);
    assert_eq!(number(9.3e18_f64).as_i64(), None, "past i64::MAX");
    assert_eq!(number(9.3e18_f64).as_u64(), Some(9_300_000_000_000_000_000));
    assert_eq!(number(1e20_f64).as_u64(), None, "past u64::MAX");
    assert_eq!(number(70_000_i64).as_i32(), Some(70_000));
    assert_eq!(number(3e9_f64).as_i32(), None);
    assert_eq!(number(-1_i64).as_u32(), None);
    assert!((number(u64::MAX).as_f64() - 1.844_674_407_370_955_2e19).abs() < 1.0);
}

#[test]
fn an_f32_is_the_real_its_shortest_decimal_reads_as() {
    assert_eq!(Value::from(0.1_f32).as_f64(), Some(0.1));
    assert_eq!(Value::from(60.0_f32).as_f64(), Some(60.0));
    assert!(
        Value::from(1.0_f32)
            .as_number()
            .is_some_and(Number::is_float)
    );
    assert!(Value::from(f32::NAN).as_f64().is_some_and(f64::is_nan));
    assert_eq!(Value::from(f32::INFINITY).as_f64(), Some(f64::INFINITY));
}

#[test]
fn an_integer_past_64_bits_is_the_real_its_digits_read_as() {
    let wide = Value::from(u128::from(u64::MAX) + 1);
    assert!(wide.as_number().is_some_and(Number::is_float));
    assert_eq!(wide.as_f64(), Some(1.844_674_407_370_955_2e19));
    assert_eq!(Value::from(i128::from(i64::MIN)).as_i64(), Some(i64::MIN));
}

#[test]
fn the_accessors_answer_for_their_type_only() {
    let values = [
        (Value::NULL, JsonType::Null),
        (Value::TRUE, JsonType::Bool),
        (Value::from(1), JsonType::Number),
        (Value::from("text"), JsonType::String),
        (Value::from(Vec::<Value>::new()), JsonType::Array),
        (Value::from(Object::new()), JsonType::Object),
    ];
    for (value, kind) in &values {
        assert_eq!(value.json_type(), *kind);
        assert_eq!(value.is_null(), *kind == JsonType::Null);
        assert_eq!(value.as_bool().is_some(), *kind == JsonType::Bool);
        assert_eq!(value.is_bool(), *kind == JsonType::Bool);
        assert_eq!(value.as_number().is_some(), *kind == JsonType::Number);
        assert_eq!(value.is_number(), *kind == JsonType::Number);
        assert_eq!(value.as_str().is_some(), *kind == JsonType::String);
        assert_eq!(value.is_string(), *kind == JsonType::String);
        assert_eq!(value.as_array().is_some(), *kind == JsonType::Array);
        assert_eq!(value.is_array(), *kind == JsonType::Array);
        assert_eq!(value.as_object().is_some(), *kind == JsonType::Object);
        assert_eq!(value.is_object(), *kind == JsonType::Object);
    }
    assert_eq!(JsonType::Bool.to_string(), "boolean");
}

#[test]
fn take_leaves_null() {
    let mut value = json!({"a": [1]});
    let taken = value["a"].clone();
    let mut member = value.get_mut("a").map(Value::take);
    assert_eq!(member.take(), Some(taken));
    assert_eq!(value, json!({"a": null}));
    assert_eq!(Value::default(), Value::NULL);
}

#[test]
fn indexing_past_the_value_gives_null() {
    let value = json!({"pools": [{"rolls": 2}]});
    assert_eq!(value["pools"][0]["rolls"], Value::from(2));
    assert_eq!(value["missing"], Value::NULL);
    assert_eq!(value["pools"][5], Value::NULL);
    assert_eq!(value["pools"]["rolls"], Value::NULL);
    assert_eq!(value.as_object().map(|o| &o["missing"]), Some(&Value::NULL));
}

#[test]
fn get_path_follows_members_and_indices() {
    let value = json!({"pools": [{"rolls": 2}]});
    assert_eq!(
        value.get_path(&["pools", "0", "rolls"]),
        Some(&Value::from(2))
    );
    assert_eq!(value.get_path(&[]), Some(&value));
    assert_eq!(value.get_path(&["pools", "x"]), None);
    assert_eq!(value.get_path(&["pools", "0", "rolls", "deeper"]), None);
}

#[test]
fn the_builder_leaves_out_what_is_absent_or_empty() {
    let mut object = Object::new().with("a", 1);
    object
        .put_opt("absent", None::<i32>)
        .put_opt("present", Some("yes"))
        .put_unless_empty("empty_list", Vec::<Value>::new())
        .put_unless_empty("empty_object", Object::new())
        .put_unless_empty("list", vec![1, 2])
        .put_unless_empty("zero", 0);
    assert_eq!(
        Value::from(object),
        json!({"a": 1, "present": "yes", "list": [1, 2], "zero": 0})
    );
}

#[test]
fn json_builds_every_kind() {
    let name = "zombie";
    let count: Option<u32> = None;
    let value = json!({
        "null": null,
        "flags": [true, false],
        "int": 1,
        "real": 1.5,
        "negative": -3,
        "name": name,
        "count": count,
        ("computed".to_owned()): {"nested": [[], {}, [null]]},
        "call": i64::from(2_u8).max(1),
    });
    let mut expected = Object::new();
    expected.insert("null", Value::Null);
    expected.insert("flags", Value::Array(vec![Value::TRUE, Value::FALSE]));
    expected.insert("int", Value::Number(1_i64.into()));
    expected.insert("real", Value::Number(1.5_f64.into()));
    expected.insert("negative", Value::from(-3));
    expected.insert("name", Value::from("zombie"));
    expected.insert("count", Value::Null);
    let nested = Object::new().with(
        "nested",
        Value::Array(vec![
            Value::Array(Vec::new()),
            Value::Object(Object::new()),
            Value::Array(vec![Value::Null]),
        ]),
    );
    expected.insert("computed", nested);
    expected.insert("call", Value::from(2));
    assert_eq!(value, Value::Object(expected.clone()));
    let keys: Vec<&str> = expected.keys().map(String::as_str).collect();
    let built: Vec<&str> = value
        .as_object()
        .into_iter()
        .flat_map(Object::keys)
        .map(String::as_str)
        .collect();
    assert_eq!(built, keys, "json! keeps the order written");
    assert!(value["real"].as_number().is_some_and(Number::is_float));
    assert!(value["int"].as_number().is_some_and(Number::is_integer));
    assert_eq!(json!([1, 2,]), Value::from(vec![1, 2]));
    assert_eq!(json!([]), Value::Array(Vec::new()));
    assert_eq!(json!({}), Value::Object(Object::new()));
    assert_eq!(json!("text"), Value::from("text"));
}

#[test]
fn values_collect_into_arrays_and_objects() {
    let array: Value = (1..=3).collect();
    assert_eq!(array, json!([1, 2, 3]));
    let object: Value = [("a", 1), ("b", 2)].into_iter().collect();
    assert_eq!(object, json!({"a": 1, "b": 2}));
    assert_eq!(Value::from(Some(1)), json!(1));
    assert_eq!(Value::from(&[1, 2][..]), json!([1, 2]));
}

#[test]
fn debug_reads_as_json() {
    let value = json!({"a": [1, 1.0, 0.5, "x", null, true]});
    assert_eq!(
        format!("{value:?}"),
        r#"{"a": [1, 1, 0.5, "x", null, true]}"#
    );
}

#[test]
fn a_value_is_the_size_of_a_string_and_its_tag() {
    assert_eq!(size_of::<Value>(), size_of::<String>() + size_of::<usize>());
}
