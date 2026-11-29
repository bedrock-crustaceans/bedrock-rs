//! The forms a style writes its sizes and colours in.

use bedrock_addon_core::schema::write_value;
use bedrock_addon_family_ddui::{BoxSize, StyleColor};
use bedrock_addon_json::Value;

/// A box size is an array of two or four integers, never a tagged object.
#[test]
fn a_box_size_is_written_as_its_array() {
    let two = write_value(&BoxSize::Two([4, 8])).expect("writes");
    let four = write_value(&BoxSize::Four([1, 2, 3, 4])).expect("writes");
    assert_eq!(two.as_array().map(Vec::len), Some(2));
    assert_eq!(four.as_array().map(Vec::len), Some(4));
}

/// A colour is an array of bytes or its hex text as written, never a tagged object.
#[test]
fn a_colour_is_written_as_its_array_or_its_text() {
    let rgba = write_value(&StyleColor::Rgba([1, 2, 3, 4])).expect("writes");
    let rgb = write_value(&StyleColor::Rgb([1, 2, 3])).expect("writes");
    let hex = write_value(&StyleColor::HexRgb("#0A0B0C".to_owned())).expect("writes");
    assert_eq!(rgba.as_array().map(Vec::len), Some(4));
    assert_eq!(rgb.as_array().map(Vec::len), Some(3));
    assert_eq!(hex, Value::from("#0A0B0C"));
}
