//! The checks after the lists are read: repeated names, the names a reference may give, and
//! the shape of a glyph sheet.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Document;
use bedrock_addon_family_font::{BUILT_IN_FONTS, FontFormat, FontMetadata, check_glyph_sheet};

use crate::common::{TTF, codes, emoticons, list, located, metadata, png};

/// Two fonts named `A`, two aliases named `L`, an alias named like a font, a font named like a
/// built-in font.
fn repeated_names() -> Document<FontMetadata> {
    list(
        r#"{ "font_format": "bitmap", "font_name": "A", "ascii_font_file": "x" },
           { "font_format": "ttf", "font_name": "A", "font_file": "y" },
           { "font_format": "ttf", "font_name": "UIFont", "font_file": "y" }"#,
        r#"{ "alias": "L", "fonts": [{ "font_reference": "A" }] },
           { "alias": "L", "fonts": [{ "font_reference": "L" }] },
           { "alias": "A", "fonts": [{ "font_reference": "UIFont" }] },
           { "alias": "RuneFont", "fonts": [{ "font_reference": "A" }] }"#,
    )
}

#[test]
fn the_later_of_two_entries_of_a_name_is_the_one_found() {
    let doc = repeated_names();
    assert_eq!(doc.font("A").unwrap().format(), Some(FontFormat::Ttf));
    assert_eq!(doc.alias("L").unwrap().fonts[0].font_reference, "L");
}

#[test]
fn a_repeated_font_or_alias_name_is_reported_and_a_built_in_name_is_not() {
    let doc = repeated_names();
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/font_name_overridden",
                Severity::Info,
                "fonts/1/font_name".to_owned()
            ),
            (
                "core/font_name_overridden",
                Severity::Info,
                "font_aliases/1/alias".to_owned()
            ),
            (
                "core/font_name_overridden",
                Severity::Info,
                "font_aliases/2/alias".to_owned()
            ),
        ],
        "a name equal to a built-in font is not reported"
    );
}

/// A repeated name is reported at the entry's place in the file, whatever the game skipped
/// before it.
#[test]
fn a_repeated_name_is_reported_at_its_place_in_the_file() {
    let doc = list(
        r#"3, { "font_format": "ttf", "font_name": "A", "font_file": "y" }, { "font_name": "A" },
           { "font_format": "ttf", "font_name": "A", "font_file": "z" }"#,
        "",
    );
    let found = located(doc.diagnostics());
    assert_eq!(
        found.last().unwrap(),
        &(
            "core/font_name_overridden",
            Severity::Info,
            "fonts/3/font_name".to_owned()
        ),
        "{found:?}"
    );
    // Of an object `fonts`, the place is the member.
    let doc = metadata(
        r#"{ "version": 1, "fonts": { "a": 3, "b": { "font_format": "ttf", "font_name": "A", "font_file": "y" }, "c": { "font_format": "ttf", "font_name": "A", "font_file": "z" } } }"#,
    );
    let found = located(doc.diagnostics());
    assert_eq!(
        found.last().unwrap(),
        &(
            "core/font_name_overridden",
            Severity::Info,
            "fonts/c/font_name".to_owned()
        ),
        "{found:?}"
    );
}

/// The game resolves a reference as it registers the names: it may name a font, a built-in
/// font or an alias before it, by its exact name.
#[test]
fn a_reference_must_name_a_font_registered_before_it() {
    let doc = list(
        TTF,
        r#"{ "alias": "X", "fonts": [{ "font_reference": "Y" }, { "font_reference": "t" }, { "font_reference": "X" }] },
           { "alias": "Y", "fonts": [{ "font_reference": "X" }, { "font_reference": "T" }, { "font_reference": "UnicodeFont" }] }"#,
    );
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/0/fonts/0/font_reference".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/0/fonts/1/font_reference".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/0/fonts/2/font_reference".to_owned()
            ),
        ],
        "a later alias, another case, and the alias itself name no font"
    );
}

#[test]
fn a_reference_may_name_every_built_in_font() {
    for built_in in BUILT_IN_FONTS {
        let doc = list(
            "",
            &format!(r#"{{ "alias": "a", "fonts": [{{ "font_reference": "{built_in}" }}] }}"#),
        );
        assert_eq!(codes(doc.diagnostics()), [], "{built_in}");
    }
}

#[test]
fn a_dropped_alias_is_no_name_a_later_alias_may_reference() {
    let doc = list(
        TTF,
        r#"{ "alias": "D", "fonts": [] }, { "alias": "X", "fonts": [{ "font_reference": "D" }] }"#,
    );
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/0/fonts".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/1/fonts/0/font_reference".to_owned()
            ),
        ]
    );
}

/// The first emoticon of a name is registered; a later one is reported at its name.
#[test]
fn a_repeated_emoticon_name_keeps_the_first_code_and_is_reported() {
    let doc =
        emoticons(r#"[{ "name": "a", "code": "0xE000" }, { "name": "a", "code": "0xE002" }]"#);
    let registered: Vec<(&str, i32)> = doc.code_points().into_iter().collect();
    assert_eq!(registered, [("a", 0xE000)]);
    assert_eq!(
        located(doc.diagnostics()),
        [(
            "core/font_name_overridden",
            Severity::Info,
            "1/name".to_owned()
        )]
    );
}

#[test]
fn a_glyph_sheet_that_is_no_square_of_a_multiple_of_sixteen_is_reported() {
    let shape = |width, height| codes(&check_glyph_sheet(&png(width, height)));
    assert_eq!(
        shape(200, 256),
        [("core/glyph_sheet_shape", Severity::Info)]
    );
    assert_eq!(
        shape(256, 200),
        [("core/glyph_sheet_shape", Severity::Info)]
    );
    assert_eq!(
        shape(200, 200),
        [("core/glyph_sheet_shape", Severity::Info)],
        "200 is no multiple of 16"
    );
    assert_eq!(shape(0, 0), [("core/glyph_sheet_shape", Severity::Info)]);
    for side in [16, 128, 256, 512, 1024] {
        assert_eq!(shape(side, side), [], "{side}");
    }
}

#[test]
fn a_glyph_sheet_that_is_no_png_is_not_judged() {
    assert_eq!(
        codes(&check_glyph_sheet(b"\xff\xd8\xff\xe0 jpeg")),
        [],
        "not judged"
    );
}
