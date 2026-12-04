//! `ambient_occlusion_exponent`: a number, read as the nearest float.

use super::obsidian;
use crate::common::{I, ours};

#[test]
fn ambient_occlusion_takes_a_number() {
    for (value, read) in [
        ("0.5", 0.5f32),
        ("2", 2.0),
        ("0", 0.0),
        ("-3.25", -3.25),
        ("1e2", 100.0),
    ] {
        let (loaded, found) = obsidian(&format!(r#""ambient_occlusion_exponent": {value}"#));
        assert_eq!(
            loaded.block("obsidian").ambient_occlusion_exponent,
            Some(read),
            "{value}"
        );
        assert_eq!(loaded.block("obsidian").ambient_occlusion_exponent(), read);
        assert_eq!(found, [], "{value}: there is no range check");
    }
}

#[test]
fn a_null_ambient_occlusion_is_the_client_s_default() {
    let (loaded, found) = obsidian(r#""ambient_occlusion_exponent": null"#);
    assert_eq!(loaded.block("obsidian").ambient_occlusion_exponent, None);
    assert_eq!(
        loaded.block("obsidian").ambient_occlusion_exponent(),
        1.0,
        "the client's default"
    );
    assert_eq!(found, []);
}

/// The information of an exponent that is no number.
fn not_a_number() -> crate::common::Found {
    ours(
        "core/invalid_type",
        I,
        "obsidian/ambient_occlusion_exponent",
    )
}

#[test]
fn an_ambient_occlusion_that_is_no_number_is_not_set() {
    // A string, array or object: the game says nothing; we tell an information.
    for value in [r#""high""#, "[0.5]", r#"{"value": 0.5}"#] {
        let (loaded, found) = obsidian(&format!(r#""ambient_occlusion_exponent": {value}"#));
        assert_eq!(
            loaded.block("obsidian").ambient_occlusion_exponent,
            None,
            "{value}"
        );
        assert_eq!(found, [not_a_number()], "{value}");
    }
}

#[test]
fn a_boolean_ambient_occlusion_is_read_as_1_or_0_with_an_information() {
    // The game applies a boolean silently.
    for (value, read) in [("true", 1.0f32), ("false", 0.0)] {
        let (loaded, found) = obsidian(&format!(r#""ambient_occlusion_exponent": {value}"#));
        assert_eq!(
            loaded.block("obsidian").ambient_occlusion_exponent,
            Some(read)
        );
        assert_eq!(found, [not_a_number()], "{value}");
    }
}

#[test]
fn an_ambient_occlusion_beyond_f32_is_the_largest_float() {
    // Ours: never an infinity the writer would refuse.
    for (value, read) in [
        ("1e39", f32::MAX),
        ("-1e39", f32::MIN),
        ("1e999", f32::MAX),
        ("-1e999", f32::MIN),
    ] {
        let (loaded, found) = obsidian(&format!(r#""ambient_occlusion_exponent": {value}"#));
        assert_eq!(
            loaded.block("obsidian").ambient_occlusion_exponent,
            Some(read),
            "{value}"
        );
        // A number that is no double is first held as the largest finite one.
        let at = "obsidian/ambient_occlusion_exponent";
        let mut expected = vec![ours("core/invalid_value", I, at)];
        if value.ends_with("e999") {
            expected.insert(0, ours("core/clamped_value", I, at));
        }
        assert_eq!(found, expected, "{value}");
    }
    // The largest float itself is a float.
    let (loaded, found) = obsidian(r#""ambient_occlusion_exponent": 3.4028234e38"#);
    assert_eq!(
        loaded.block("obsidian").ambient_occlusion_exponent,
        Some(f32::MAX)
    );
    assert_eq!(found, []);
}
