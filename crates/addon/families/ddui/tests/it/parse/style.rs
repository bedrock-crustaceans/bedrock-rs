//! Form styles (`ddui/styling`, `minecraft:ui-style`, 1.26.60) read: the schema, the
//! defaults, the conversion texts and the strict mask. There is no vanilla style file; every
//! document is hand-written from the game's schema.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_ddui::{
    BorderImageRepeat, BoxSize, FormLabelStyle, FormPanelStyle, FormTextFieldStyle, StyleColor,
    StyleComponents, UiStyle, UiStyleId,
};

use crate::common::*;

const BOX_2: &str = "Expected [top, right].";
const BOX_4: &str = "Expected [top, right, bottom, left].";
const RGBA: &str = "Expected [r, g, b, a], with values in the 0-255 range, or a hex value with 8 characters (e.g. ARGB as #FFFFFFFF).";
const RGB: &str = "Expected [r, g, b], with values in the 0-255 range, or a hex value with 6 characters (e.g. RGB as #FFFFFF).";

/// Every member of the three components, held as written: the golden value.
#[test]
fn a_style_with_every_member_reads_as_written() {
    let text = style_json(&format!("{PANEL_STYLE}, {LABEL_STYLE}, {TEXTFIELD_STYLE}"));
    let document = loads(style(&text));
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.version().written, None);
    let mut textfield = FormTextFieldStyle::new(
        StyleColor::Rgba([255, 255, 255, 255]),
        StyleColor::Rgb([255, 255, 255]),
        StyleColor::HexRgb("#3366FF".to_owned()),
        StyleColor::HexArgb("#80FFFFFF".to_owned()),
    );
    textfield.default_image = Some("textures/ui/tf".to_owned());
    textfield.hovered_image = Some("textures/ui/tf_hover".to_owned());
    textfield.disabled_image = Some("textures/ui/tf_disabled".to_owned());
    textfield.focused_image = Some("textures/ui/tf_focus".to_owned());
    textfield.panel_image = Some("textures/ui/tf_panel".to_owned());
    let expected = UiStyle::new(
        UiStyleId::parse("demo:style"),
        StyleComponents {
            form_panel: Some(FormPanelStyle {
                padding: Some(BoxSize::Two([2, 4])),
                image: Some("textures/ui/form_bg".to_owned()),
                image_repeat_top_bottom: Some(BorderImageRepeat::Repeat),
                image_repeat_right_left: Some(BorderImageRepeat::Stretch),
            }),
            form_label: Some(FormLabelStyle {
                color: Some(StyleColor::HexArgb("#FF101010".to_owned())),
                shadow: Some(false),
            }),
            form_textfield: Some(textfield),
        },
    );
    assert_eq!(*document.value(), expected);
    assert_eq!(document.components.len(), 3);
}

/// Defaults: a label that writes neither member has opaque black text with a shadow.
#[test]
fn a_label_without_members_is_opaque_black_with_a_shadow() {
    let document = loads(style(&style_json(r#""minecraft:form_label": {}"#)));
    let label = document.components.form_label.as_ref().unwrap();
    assert_eq!(label.color, None);
    assert_eq!(label.shadow, None);
    assert_eq!(label.color(), StyleColor::Rgba([0, 0, 0, 255]));
    assert_eq!(label.color(), FormLabelStyle::DEFAULT_COLOR);
    assert!(label.shadow());
    assert_eq!(label.color().rgba(), Some([0, 0, 0, 255]));
}

/// A written value wins over the default.
#[test]
fn a_label_s_written_colour_and_shadow_win_over_the_defaults() {
    let text = style_json(r#""minecraft:form_label": { "color": [1, 2, 3], "shadow": false }"#);
    let label = loads(style(&text)).components.form_label.clone().unwrap();
    assert_eq!(label.color(), StyleColor::Rgb([1, 2, 3]));
    assert!(!label.shadow());
}

/// A panel without members is every member left out.
#[test]
fn a_panel_without_members_is_the_default_panel() {
    let document = loads(style(&style_json(r#""minecraft:form_panel": {}"#)));
    assert_eq!(
        document.components.form_panel,
        Some(FormPanelStyle::default())
    );
}

/// The game's minimum size of 1: `components` holds at least one.
#[test]
fn a_style_without_a_component_is_refused() {
    assert_eq!(
        style_refused(&style_json("")),
        [error(
            "core/invalid_value",
            "minecraft:ui-style/components",
            "invalid value"
        )]
    );
}

/// Both members of `Style` are required.
#[test]
fn a_style_without_its_components_member_is_refused() {
    let text = style_json(r#""minecraft:form_label": {}"#).replace(r#""components""#, r#""parts""#);
    assert_eq!(
        style_refused(&text),
        [
            error(
                "core/unrecognized_field",
                "minecraft:ui-style/parts",
                "unrecognized field"
            ),
            error(
                "core/missing_required_field",
                "minecraft:ui-style/components",
                "missing required field"
            ),
        ]
    );
}

/// The strict mask 0xfffc: an unknown component (`0x400`) is an error that refuses the file.
#[test]
fn an_unknown_style_component_refuses_the_file() {
    let text = style_json(r#""minecraft:form_label": {}, "minecraft:form_button": {}"#);
    assert_eq!(
        style_refused(&text),
        [error(
            "core/unrecognized_component",
            "minecraft:ui-style/components/minecraft:form_button",
            "unrecognized component"
        )]
    );
}

/// The strict mask 0xfffc: an unknown member (`0x4`), of a component or of the description,
/// is an error that refuses the file.
#[test]
fn an_unknown_member_of_a_style_refuses_the_file() {
    let text = style_json(r#""minecraft:form_panel": { "margin": [1, 2] }"#);
    assert_eq!(
        style_refused(&text),
        [error(
            "core/unrecognized_field",
            "minecraft:ui-style/components/minecraft:form_panel/margin",
            "unrecognized field"
        )]
    );
    let text = style_json(r#""minecraft:form_label": {}"#).replace(
        r#""identifier": "demo:style""#,
        r#""identifier": "demo:style", "name": "x""#,
    );
    assert_eq!(
        style_refused(&text),
        [error(
            "core/unrecognized_field",
            "minecraft:ui-style/description/name",
            "unrecognized field"
        )]
    );
}

/// A member written `null` is present and fails its type.
#[test]
fn a_null_style_member_is_a_wrong_type() {
    for (member, at) in [
        (
            r#""minecraft:form_label": { "shadow": null }"#,
            "minecraft:ui-style/components/minecraft:form_label/shadow",
        ),
        (
            r#""minecraft:form_label": { "color": null }"#,
            "minecraft:ui-style/components/minecraft:form_label/color",
        ),
        (
            r#""minecraft:form_panel": { "image": null }"#,
            "minecraft:ui-style/components/minecraft:form_panel/image",
        ),
        (
            r#""minecraft:form_panel": null"#,
            "minecraft:ui-style/components/minecraft:form_panel",
        ),
    ] {
        let got = style_refused(&style_json(member));
        assert_eq!(got.len(), 1, "{member}: {got:?}");
        assert_eq!(
            (got[0].0, got[0].1, got[0].2.as_str()),
            (Severity::Error, "core/invalid_type", at)
        );
    }
}

/// `BoxSize2D | BoxSize4D`: two or four integers.
#[test]
fn a_padding_reads_as_two_or_four_integers() {
    let read = |value: &str| {
        loads(style(&padding(value)))
            .components
            .form_panel
            .clone()
            .unwrap()
            .padding
    };
    assert_eq!(read("[1, -2]"), Some(BoxSize::Two([1, -2])));
    assert_eq!(read("[1, 2, 3, 4]"), Some(BoxSize::Four([1, 2, 3, 4])));
}

/// Two sides stand for top and bottom, right and left.
#[test]
fn a_padding_of_two_sides_stands_for_all_four() {
    assert_eq!(BoxSize::Two([1, 2]).sides(), [1, 2, 1, 2]);
}

/// Another count, or an element beyond 32 bits, is refused with the conversion's text.
#[test]
fn a_padding_of_another_count_is_refused_with_the_conversion_s_text() {
    let at = "minecraft:ui-style/components/minecraft:form_panel/padding";
    for (value, text, id) in [
        ("[]", BOX_2, "ddui/box_size_2"),
        ("[1]", BOX_2, "ddui/box_size_2"),
        ("[1, 2, 3]", BOX_4, "ddui/box_size_4"),
        ("[1, 2, 3, 4, 5]", BOX_4, "ddui/box_size_4"),
        ("[2147483648, 0]", BOX_2, "ddui/box_size_2"),
        ("[-2147483649, 0]", BOX_2, "ddui/box_size_2"),
    ] {
        assert_eq!(
            style_refused(&padding(value)),
            [error(id, at, text)],
            "{value}"
        );
    }
}

/// An element that is no integer, or a padding that is no array, is a wrong type.
#[test]
fn a_padding_that_is_no_array_of_integers_is_a_wrong_type() {
    let at = "minecraft:ui-style/components/minecraft:form_panel/padding";
    assert_eq!(
        style_refused(&padding("[1.5, 2]")),
        [error(
            "core/invalid_type",
            &format!("{at}/0"),
            "wrong JSON type"
        )]
    );
    assert_eq!(
        style_refused(&padding("[1, \"2\"]")),
        [error(
            "core/invalid_type",
            &format!("{at}/1"),
            "wrong JSON type"
        )]
    );
    assert_eq!(
        style_refused(&padding("4")),
        [error("core/invalid_type", at, "wrong JSON type")]
    );
}

/// `Color255RGBA | Color255RGB` (the game's colour type), RGBA tried first.
#[test]
fn a_colour_reads_as_rgba_or_rgb_in_integers_or_hex() {
    let read = |value: &str| {
        loads(style(&label_color(value)))
            .components
            .form_label
            .clone()
            .unwrap()
            .color
            .unwrap()
    };
    assert_eq!(
        read("[0, 128, 255, 64]"),
        StyleColor::Rgba([0, 128, 255, 64])
    );
    assert_eq!(read("[0, 128, 255]"), StyleColor::Rgb([0, 128, 255]));
    let argb = read(r##""#40aBcDeF""##);
    assert_eq!(argb, StyleColor::HexArgb("#40aBcDeF".to_owned()));
    assert_eq!(argb.rgba(), Some([0xab, 0xcd, 0xef, 0x40]));
    let rgb = read(r##""#aBcDeF""##);
    assert_eq!(rgb, StyleColor::HexRgb("#aBcDeF".to_owned()));
    assert_eq!(rgb.rgba(), Some([0xab, 0xcd, 0xef, 0xff]));
}

/// A colour of neither form is refused with the text of the form it was nearest.
#[test]
fn a_colour_of_neither_form_is_refused_with_the_conversion_s_text() {
    let at = "minecraft:ui-style/components/minecraft:form_label/color";
    for (value, text, id) in [
        ("[256, 0, 0, 0]", RGBA, "ddui/color_rgba"),
        ("[-1, 0, 0, 0]", RGBA, "ddui/color_rgba"),
        ("[0, 0]", RGBA, "ddui/color_rgba"),
        ("[0, 0, 0, 0, 0]", RGBA, "ddui/color_rgba"),
        ("[256, 0, 0]", RGB, "ddui/color_rgb"),
        (r##""#12345""##, RGBA, "ddui/color_rgba"),
        (r##""#GGGGGG""##, RGB, "ddui/color_rgb"),
        (r#""FFFFFFFF""#, RGBA, "ddui/color_rgba"),
        (r#""""#, RGBA, "ddui/color_rgba"),
    ] {
        assert_eq!(
            style_refused(&label_color(value)),
            [error(id, at, text)],
            "{value}"
        );
    }
}

/// An element that is no integer, or a colour that is neither an array nor a string, is a
/// wrong type.
#[test]
fn a_colour_that_is_no_array_of_integers_or_string_is_a_wrong_type() {
    let at = "minecraft:ui-style/components/minecraft:form_label/color";
    assert_eq!(
        style_refused(&label_color("[1, 2, 3.0]")),
        [error(
            "core/invalid_type",
            &format!("{at}/2"),
            "wrong JSON type"
        )]
    );
    assert_eq!(
        style_refused(&label_color("{}")),
        [error("core/invalid_type", at, "wrong JSON type")]
    );
}

/// The four colours of a text field are required.
#[test]
fn a_text_field_without_one_of_its_four_colours_is_refused() {
    let text = style_json(
        r#""minecraft:form_textfield": { "text_color": [0, 0, 0], "caret_color": [0, 0, 0], "text_color_disabled": [0, 0, 0] }"#,
    );
    assert_eq!(
        style_refused(&text),
        [error(
            "core/missing_required_field",
            "minecraft:ui-style/components/minecraft:form_textfield/selection_background_color",
            "missing required field"
        )]
    );
}

/// With its four colours a text field loads; its images are optional.
#[test]
fn a_text_field_with_its_four_colours_and_no_image_loads() {
    let text = style_json(
        r#""minecraft:form_textfield": { "text_color": [0, 0, 0], "caret_color": [0, 0, 0], "selection_background_color": [0, 0, 0], "text_color_disabled": [0, 0, 0] }"#,
    );
    let field = loads(style(&text))
        .components
        .form_textfield
        .clone()
        .unwrap();
    assert_eq!(field.panel_image, None);
}

/// `BorderImageRepeatType`: `stretch` (0) and `repeat` (1).
#[test]
fn an_image_repeat_is_named_stretch_or_repeat() {
    assert_eq!(
        BorderImageRepeat::from_name("stretch"),
        Some(BorderImageRepeat::Stretch)
    );
    assert_eq!(BorderImageRepeat::Repeat.name(), "repeat");
}

/// Any other name, compared with case, is an invalid value; a number is a wrong type.
#[test]
fn an_image_repeat_of_another_name_is_refused() {
    let at = "minecraft:ui-style/components/minecraft:form_panel/image_repeat_top_bottom";
    for value in [r#""Stretch""#, r#""tile""#, r#""""#] {
        assert_eq!(
            style_refused(&image_repeat(value)),
            [error("core/invalid_value", at, "invalid value")],
            "{value}"
        );
    }
    assert_eq!(
        style_refused(&image_repeat("0")),
        [error("core/invalid_type", at, "wrong JSON type")]
    );
}

/// The identifier's namespace constraint of roots and compositions holds for styles.
#[test]
fn a_style_identifier_without_a_namespace_is_refused() {
    let got = style_refused(&style_json_at(
        r#""beta""#,
        "nonamespace",
        r#""minecraft:form_label": {}"#,
    ));
    assert_eq!(
        got,
        [error(
            "ddui/not_namespaced",
            "minecraft:ui-style/description/identifier",
            NAMESPACE_TEXT
        )]
    );
}
