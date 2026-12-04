//! The saved values: numbers, strings and lists of strings.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::settings::SettingValue;

use crate::pack::settings::common::{
    WORLD, at, closes, document, loads, loads_text, names, one_entry, refused, refused_text,
};

/// The value `banana:x` of a 1.21.100 document holding `value` (a JSON value's text).
fn value_of(value: &str) -> SettingValue {
    let text = document(
        "\"1.21.100\"",
        &one_entry(&format!(r#"{{"banana:x": {value}}}"#)),
    );
    loads_text(&text).settings[0].values["banana:x"].clone()
}

#[test]
fn a_1_26_40_string_list_loads() {
    let settings = loads("v1_26_40_string_list.json");
    assert!(
        settings.diagnostics().is_empty(),
        "{:#?}",
        settings.diagnostics()
    );
    assert_eq!(
        settings.settings[0].values["banana:fruits"],
        SettingValue::StringList(vec!["apple".to_owned(), "cherry".to_owned()])
    );
}

#[test]
fn a_list_at_1_21_100_is_a_type_error_and_fails_the_file() {
    let name = "array_at_1_21_100.json";
    let found = refused(name);
    assert_eq!(
        names(&found, Severity::Error),
        ["core/invalid_type", "pack_settings/load_failed"]
    );
    let typed = at(
        &found,
        "minecraft:pack_settings/settings/0/values/banana:fruits",
    );
    assert!(matches!(typed[..], [d] if matches!(d.code.id(), "core/invalid_type")));
    closes(&found, name);
}

#[test]
fn an_integer_value_reads_as_a_float() {
    let settings = loads("integer_value.json");
    assert_eq!(
        settings.settings[0].values["banana:slider"],
        SettingValue::Float(5.0)
    );
}

#[test]
fn an_empty_settings_list_loads_with_no_entries() {
    let settings = loads("empty_settings.json");
    assert!(settings.settings.is_empty());
    assert!(settings.diagnostics().is_empty());
}

#[test]
fn an_integer_of_any_size_reads_as_the_nearest_float() {
    #[allow(
        clippy::cast_precision_loss,
        reason = "the test pins how a large integer rounds when cast to f32"
    )]
    for (text, expected) in [
        ("16777217", 16_777_216.0_f32),
        ("9007199254740993", 9_007_199_254_740_993_u64 as f32),
        ("18446744073709551615", u64::MAX as f32),
        ("-9223372036854775808", i64::MIN as f32),
        ("123456789012345678901234567890", 1.234_567_9e29),
        ("-123456789012345678901234567890", -1.234_567_9e29),
        ("0", 0.0),
        ("-7", -7.0),
        ("2.5e3", 2500.0),
    ] {
        assert_eq!(value_of(text), SettingValue::Float(expected), "{text}");
    }
}

#[test]
fn a_string_of_digits_stays_a_string() {
    assert_eq!(
        value_of("\"123456789012345678901234567890\""),
        SettingValue::String("123456789012345678901234567890".to_owned())
    );
    assert_eq!(value_of("\"5\""), SettingValue::String("5".to_owned()));
}

#[test]
fn a_list_takes_strings_only_whatever_the_size_of_a_number_in_it() {
    for list in [
        r#"["apple", 5]"#,
        r#"["apple", 123456789012345678901234567890]"#,
        r"[123456789012345678901234567890]",
        r#"["apple", ["cherry"]]"#,
    ] {
        let text = document(
            "\"1.26.40\"",
            &one_entry(&format!(r#"{{"banana:x": {list}}}"#)),
        );
        let found = refused_text(WORLD, &text);
        assert_eq!(
            names(&found, Severity::Error),
            ["core/invalid_type", "pack_settings/load_failed"],
            "{list}"
        );
    }
    let text = document(
        "\"1.26.40\"",
        &one_entry(r#"{"banana:x": ["123456789012345678901234567890", "5"]}"#),
    );
    assert_eq!(
        loads_text(&text).settings[0].values["banana:x"],
        SettingValue::StringList(vec![
            "123456789012345678901234567890".to_owned(),
            "5".to_owned()
        ])
    );
}

/// A number whose nearest `f32` is infinite has no JSON form to write back: it is read as the
/// largest finite `f32` of its sign, with an information at the value (the game reads the
/// float without a line), and the file still loads and writes. Both
/// ends: the largest finite `f32` reads as itself without a finding.
#[test]
fn a_number_beyond_f32_is_read_as_the_largest_finite_float_with_an_information() {
    for (number, expected, warned) in [
        ("1e39", f32::MAX, true),
        ("-1e39", f32::MIN, true),
        ("1e400", f32::MAX, true),
        ("-1e400", f32::MIN, true),
        ("3.5e38", f32::MAX, true),
        // The largest integer the text reader takes (2^128 - 1) is nearer to 2^128 than to
        // the largest finite `f32`.
        ("340282366920938463463374607431768211455", f32::MAX, true),
        (
            "-170141183460469231731687303715884105728",
            -1.701_411_8e38,
            false,
        ),
        ("3.4028235e38", f32::MAX, false),
        ("-3.4028235e38", f32::MIN, false),
        ("340282350000000000000000000000000000000", f32::MAX, false),
    ] {
        let text = document(
            "\"1.21.100\"",
            &one_entry(&format!(r#"{{"banana:x": {number}, "banana:y": 2}}"#)),
        );
        let loaded = loads_text(&text);
        let values = &loaded.settings[0].values;
        assert_eq!(
            values["banana:x"],
            SettingValue::Float(expected),
            "{number}"
        );
        assert_eq!(values["banana:y"], SettingValue::Float(2.0), "{number}");
        let warnings: Vec<_> = loaded
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Info)
            .map(|d| (d.code.id(), d.location.json_path.to_string()))
            .collect();
        let expected_warnings: &[_] = if warned {
            &[(
                "core/invalid_value",
                "minecraft:pack_settings/settings/0/values/banana:x".to_owned(),
            )]
        } else {
            &[]
        };
        assert_eq!(warnings, expected_warnings, "{number}");
        assert!(names(loaded.diagnostics(), Severity::Error).is_empty());
    }
}

/// An integer beyond 128 bits (2^128, below -2^127, 400 digits) is the double it spells, as
/// any integer too large for 64 bits is to the text reader (core): the value is read like the same number written as a
/// real, and clamped with the warning where its nearest `f32` is infinite.
#[test]
fn an_integer_beyond_128_bits_is_read_as_the_double_it_spells() {
    let digits = "9".repeat(400);
    for (number, expected, warned) in [
        (
            "340282366920938463463374607431768211456".to_owned(),
            f32::MAX,
            true,
        ),
        (
            "-170141183460469231731687303715884105729".to_owned(),
            -1.701_411_8e38,
            false,
        ),
        (digits.clone(), f32::MAX, true),
        (format!("-{digits}"), f32::MIN, true),
    ] {
        let text = document(
            "\"1.21.100\"",
            &one_entry(&format!(r#"{{"banana:x": {number}, "banana:y": 2}}"#)),
        );
        let loaded = loads_text(&text);
        let values = &loaded.settings[0].values;
        assert_eq!(
            values["banana:x"],
            SettingValue::Float(expected),
            "{number}"
        );
        assert_eq!(values["banana:y"], SettingValue::Float(2.0), "{number}");
        let warnings: Vec<_> = loaded
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Info)
            .map(|d| (d.code.id(), d.location.json_path.to_string()))
            .collect();
        let expected_warnings: &[_] = if warned {
            &[(
                "core/invalid_value",
                "minecraft:pack_settings/settings/0/values/banana:x".to_owned(),
            )]
        } else {
            &[]
        };
        assert_eq!(warnings, expected_warnings, "{number}");
        assert!(names(loaded.diagnostics(), Severity::Error).is_empty());
    }
}
