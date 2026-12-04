//! Numbers as the writer spells them: `f32` in the shortest form that reads back to the same
//! `f32` with a `.0` on integral values, a raw number in the shortest spelling of its kind, and a
//! non-finite number refused as `EncodeError::NotRepresentable` at its JSON path.

use bedrock_addon_json::{EncodeError, ToJson, Unrepresentable, Value, from_str_jsonc, to_text};
use indexmap::IndexMap;

use super::compact;

fn not_representable<T: ToJson>(value: &T) -> Unrepresentable {
    match to_text(value) {
        Err(EncodeError::NotRepresentable { what, .. }) => what,
        other => panic!("{other:?}"),
    }
}

/// The path of the first value `value` cannot write.
fn not_representable_at<T: ToJson>(value: &T) -> String {
    match to_text(value) {
        Err(EncodeError::NotRepresentable { at, .. }) => at.to_string(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn not_representable_names_the_member_by_its_json_path() {
    let mut map: IndexMap<String, Vec<f32>> = IndexMap::new();
    map.insert("ok".into(), vec![1.0]);
    map.insert("scale".into(), vec![0.5, f32::INFINITY]);
    assert_eq!(not_representable_at(&map), "scale/1");
}

#[test]
fn f32_is_written_shortest_with_a_real_tag() {
    assert_eq!(
        compact(&vec![1.0f32, 0.1, -2.5, 100.0, 3e9, 1e-7, 1e20, -0.0]),
        "[1.0,0.1,-2.5,100.0,3000000000.0,1e-7,1e20,-0.0]"
    );
}

#[test]
fn f64_and_integers_are_written_as_their_json_type() {
    assert_eq!(compact(&vec![1.0f64, 0.1]), "[1.0,0.1]");
    assert_eq!(compact(&vec![u64::MAX]), "[18446744073709551615]");
    assert_eq!(compact(&vec![i64::MIN]), "[-9223372036854775808]");
}

#[test]
fn a_value_keeps_its_number_tags_and_member_order() {
    let value: Value =
        from_str_jsonc(r#"{"b": 1.0, "a": [1, -0.0, 2.5e3], "c": "18446744073709551616"}"#)
            .unwrap();
    assert_eq!(
        compact(&value),
        r#"{"b":1.0,"a":[1,-0.0,2500.0],"c":"18446744073709551616"}"#
    );
}

#[test]
fn nan_and_infinities_are_not_representable() {
    assert_eq!(not_representable(&vec![f32::NAN]), Unrepresentable::NaN);
    assert_eq!(
        not_representable(&vec![f32::INFINITY]),
        Unrepresentable::Infinity
    );
    assert_eq!(
        not_representable(&vec![f64::NEG_INFINITY]),
        Unrepresentable::NegativeInfinity
    );
    assert_eq!(
        not_representable(&Value::from(f64::NAN)),
        Unrepresentable::NaN
    );
}

#[cfg(feature = "molang")]
#[test]
fn a_non_finite_molang_constant_is_refused() {
    let constant = molang::json::MolangValueRepr::Const(f32::NAN);
    assert_eq!(not_representable(&constant), Unrepresentable::NaN);
    let constant = molang::json::MolangValueRepr::Const(f32::NEG_INFINITY);
    assert_eq!(
        not_representable(&constant),
        Unrepresentable::NegativeInfinity
    );
}

/// A number held as a raw `Value` (an unknown member, an opaque member) is written as the
/// shortest spelling of its value in its kind: an integer token stays an integer, a real
/// token stays a real (with `.0` when whole). The author's token is not kept.
#[test]
fn a_raw_number_is_written_as_the_shortest_spelling_of_its_value_in_its_kind() {
    for (written, expected) in [
        // Reals: the exponent, the sign of the exponent, trailing and leading zeros go.
        ("1e2", "100.0"),
        ("1E+2", "100.0"),
        ("100.0", "100.0"),
        ("1.50", "1.5"),
        ("0.1e1", "1.0"),
        ("2.5e3", "2500.0"),
        ("1e-2", "0.01"),
        ("1e22", "1e22"),
        ("1.0e+22", "1e22"),
        ("123456789012345678901234567890.0", "1.2345678901234568e29"),
        ("0.0", "0.0"),
        ("-0.0", "-0.0"),
        ("-0e0", "-0.0"),
        ("0.10000000149011612", "0.10000000149011612"),
        // Integers: the value, no sign on zero, no leading zeros.
        ("100", "100"),
        ("-7", "-7"),
        ("-0", "0"),
        ("007", "7"),
        ("-007", "-7"),
        ("18446744073709551615", "18446744073709551615"),
        ("-9223372036854775808", "-9223372036854775808"),
        // An integer beyond 64 bits is the double it spells.
        ("18446744073709551616", "1.8446744073709552e19"),
    ] {
        let text = format!(r#"{{"n":[{written}]}}"#);
        let value: Value = bedrock_addon_json::from_str_jsonc(&text).unwrap();
        let out = compact(&value);
        assert_eq!(out, format!(r#"{{"n":[{expected}]}}"#), "`{written}`");
        // The written token is a fixed point, and the value is the one read.
        let again: Value = bedrock_addon_json::from_str_jsonc(&out).unwrap();
        assert_eq!(again, value, "`{written}`");
        assert_eq!(compact(&again), out, "`{written}`");
    }
}

/// The kind is the token's: `1.0` and `1` are different values to a raw `Value`, so neither is
/// written as the other.
#[test]
fn a_raw_number_keeps_its_kind() {
    let read = |text: &str| -> Value { bedrock_addon_json::from_str_jsonc(text).unwrap() };
    assert_ne!(compact(&read("1.0")), compact(&read("1")));
    assert_eq!(compact(&read("1.0")), "1.0");
    assert_eq!(compact(&read("1")), "1");
    assert!(read("1.0").as_number().unwrap().is_float());
    assert!(read("1e2").as_number().unwrap().is_float());
    assert!(read("-0").as_number().unwrap().is_integer());
    assert_eq!(read("-0").as_i64(), Some(0));
    assert!(
        read("-0.0")
            .as_number()
            .unwrap()
            .as_f64()
            .is_sign_negative()
    );
}
