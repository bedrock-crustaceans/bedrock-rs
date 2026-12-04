//! Reading a version from a JSON array the way the game does, with jsoncpp's conversions of each
//! element, beside the numbers-only `from_json`.

use bedrock_addon_core::version::SemVersion;
use bedrock_addon_test_support::json::strict as json;

fn read(text: &str) -> Option<SemVersion> {
    SemVersion::from_json_array(json(text).as_array().unwrap().as_slice())
}

#[test]
fn null_and_booleans_convert_and_reals_truncate() {
    assert_eq!(read("[1, 21, 0]"), Some(SemVersion::new(1, 21, 0)));
    assert_eq!(read("[true, false, true]"), Some(SemVersion::new(1, 0, 1)));
    assert_eq!(read("[null, 1, 0]"), Some(SemVersion::new(0, 1, 0)));
    assert_eq!(read("[1.5, 14, 0.9]"), Some(SemVersion::new(1, 14, 0)));
    assert_eq!(
        read("[65535.9, -0.0, 0]"),
        Some(SemVersion::new(65535, 0, 0))
    );
}

#[test]
fn what_does_not_convert_to_a_u16_is_unreadable() {
    for text in [
        "[1, 2]",
        "[1, 2, 3, 4]",
        "[]",
        "[-1, 0, 0]",
        "[-0.5, 0, 0]",
        "[65536, 0, 0]",
        "[65536.0, 0, 0]",
        r#"["1", 0, 0]"#,
        "[[1], 0, 0]",
        "[{}, 0, 0]",
    ] {
        assert_eq!(read(text), None, "{text}");
    }
}

#[test]
fn from_json_stays_numbers_only() {
    assert_eq!(SemVersion::from_json(&json("[true, 0, 0]")), None);
    assert_eq!(SemVersion::from_json(&json("[null, 1, 0]")), None);
}
