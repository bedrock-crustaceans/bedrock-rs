//! The layout of the written text: `WriteStyle` defaulting to two spaces and a trailing newline,
//! the other indents, `IndexMap` order kept and strings escaped.

use bedrock_addon_json::{Indent, WriteStyle, Writing, write_text};
use indexmap::IndexMap;

use super::compact;

#[test]
fn write_style_defaults_to_two_spaces_and_a_trailing_newline() {
    assert_eq!(
        WriteStyle::default(),
        WriteStyle {
            indent: Indent::Spaces(2),
            trailing_newline: true,
        }
    );
}

#[test]
fn a_tab_or_four_space_indent_and_no_trailing_newline_are_written_as_asked() {
    let list = vec![1u8, 2];
    let mut out = Vec::new();
    let tabs = WriteStyle {
        indent: Indent::Tab,
        trailing_newline: false,
    };
    write_text(&list, &mut out, tabs, Writing::REAL).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "[\n\t1,\n\t2\n]");
    let mut out = Vec::new();
    let four = WriteStyle {
        indent: Indent::Spaces(4),
        ..WriteStyle::default()
    };
    write_text(&list, &mut out, four, Writing::REAL).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "[\n    1,\n    2\n]\n");
    assert_eq!(compact(&list), "[1,2]");
}

#[test]
fn a_map_is_written_in_its_order() {
    let map: IndexMap<String, u8> = [("b", 1), ("a", 2), ("c", 3)]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
    assert_eq!(compact(&map), r#"{"b":1,"a":2,"c":3}"#);
}

#[test]
fn a_string_is_written_with_its_quote_backslash_and_control_characters_escaped() {
    assert_eq!(
        compact(&"a\"b\\c\nd\u{1}é".to_owned()),
        r#""a\"b\\c\nd\u0001é""#
    );
}
