//! Unit tests of the crate-private parts; the fixture rows are in `tests/animation.rs` and
//! `tests/animation_controller.rs`.

use super::read::text_of;
use bedrock_addon_json::{Object, Value};

#[test]
fn a_root_with_comments_is_read_at_its_value() {
    let text = text_of(b"// note\n { \"a\": 1 }").unwrap();
    assert_eq!(text.value.as_object().map(Object::len), Some(1));
}

#[test]
fn a_float_that_is_not_finite_is_written_as_a_refusal() {
    use bedrock_addon_json::{EncodeError, Unrepresentable, WriteStyle, Writing, to_text_with};
    let mut curve = Object::new();
    curve.insert("a", 0.1_f32);
    let written = Value::from(curve.clone());
    assert_eq!(
        to_text_with(&written, WriteStyle::default(), Writing::REAL)
            .unwrap()
            .split_whitespace()
            .collect::<String>(),
        r#"{"a":0.1}"#
    );
    curve.insert("b", f32::NAN);
    let written = Value::from(curve);
    assert!(matches!(
        to_text_with(&written, WriteStyle::default(), Writing::REAL),
        Err(EncodeError::NotRepresentable {
            what: Unrepresentable::NaN,
            ..
        })
    ));
}
