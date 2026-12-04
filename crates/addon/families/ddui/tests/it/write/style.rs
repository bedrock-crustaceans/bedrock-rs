//! Form styles written back: as authored, in the forms the game reads, and refused where the
//! reader would refuse them.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::schema::write_value;
use bedrock_addon_family_ddui::{
    BoxSize, FormLabelStyle, FormPanelStyle, StyleColor, StyleComponents, UiStyle, UiStyleId,
};
use bedrock_addon_json::Value;

use crate::common::*;

/// Every member of the three components.
#[test]
fn a_style_with_every_member_writes_back_as_authored() {
    style_round_trips(&style_json(&format!(
        "{PANEL_STYLE}, {LABEL_STYLE}, {TEXTFIELD_STYLE}"
    )));
}

/// The defaults of a component without members are not written.
#[test]
fn a_component_without_members_writes_back_without_them() {
    style_round_trips(&style_json(r#""minecraft:form_label": {}"#));
    style_round_trips(&style_json(r#""minecraft:form_panel": {}"#));
}

#[test]
fn a_padding_at_the_edges_of_32_bits_writes_back_as_authored() {
    style_round_trips(&padding("[0, 2147483647, -2147483648, 3]"));
}

#[test]
fn a_hex_colour_writes_back_as_authored() {
    style_round_trips(&label_color(r##""#40aBcDeF""##));
}

#[test]
fn a_text_field_with_its_four_colours_writes_back_as_authored() {
    style_round_trips(&style_json(
        r#""minecraft:form_textfield": { "text_color": [0, 0, 0], "caret_color": [0, 0, 0], "selection_background_color": [0, 0, 0], "text_color_disabled": [0, 0, 0] }"#,
    ));
}

#[test]
fn an_image_repeat_writes_back_as_authored() {
    style_round_trips(&image_repeat(r#""repeat""#));
}

/// The writer refuses what the reader refuses, with its path.
#[test]
fn the_writer_refuses_a_style_the_reader_refuses_with_its_path() {
    let empty = UiStyle::new(UiStyleId::parse("demo:s"), StyleComponents::default());
    assert_eq!(refused_at(&empty), "components");
    let mut bad = empty.clone();
    bad.components.form_label = Some(FormLabelStyle {
        color: Some(StyleColor::HexArgb("#123".to_owned())),
        shadow: None,
    });
    assert_eq!(refused_at(&bad), "components/minecraft:form_label/color");
    let mut nameless = bad.clone();
    nameless.description.identifier = UiStyleId::parse("x");
    assert_eq!(refused_at(&nameless), "description/identifier");
}

/// A built style writes text that loads equal.
#[test]
fn a_built_style_writes_text_that_loads_equal() {
    let mut built = UiStyle::new(UiStyleId::parse("demo:s"), StyleComponents::default());
    built.components.form_panel = Some(FormPanelStyle {
        padding: Some(BoxSize::Four([1, 2, 3, 4])),
        ..FormPanelStyle::default()
    });
    let written = built.to_json().unwrap();
    assert_eq!(*loads(style(&written)).value(), built);
}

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
