//! `Span::line_col`: the line and column of a finding's offset in the file as written.

use bedrock_addon_json::Span;

#[test]
fn the_line_and_column_of_an_offset_in_lf_text() {
    let text = "{\n  \"a\": 1,\n  \"b\": 2\n}";
    let b = u32::try_from(text.find("\"b\"").unwrap()).unwrap();
    assert_eq!(Span { offset: 0, len: 1 }.line_col(text), (1, 1));
    assert_eq!(Span { offset: b, len: 3 }.line_col(text), (3, 3));
}

#[test]
fn crlf_text_has_the_lines_and_columns_of_lf_text() {
    let lf = "{\n  \"a\": 1,\n  \"b\": 2\n}";
    let crlf = lf.replace('\n', "\r\n");
    let b_lf = u32::try_from(lf.find("\"b\"").unwrap()).unwrap();
    let b_crlf = u32::try_from(crlf.find("\"b\"").unwrap()).unwrap();
    assert_eq!(
        Span {
            offset: b_crlf,
            len: 3
        }
        .line_col(&crlf),
        (3, 3)
    );
    assert_eq!(
        Span {
            offset: b_crlf,
            len: 3
        }
        .line_col(&crlf),
        Span {
            offset: b_lf,
            len: 3
        }
        .line_col(lf)
    );
    let close = u32::try_from(crlf.len() - 1).unwrap();
    assert_eq!(
        Span {
            offset: close,
            len: 1
        }
        .line_col(&crlf),
        (4, 1)
    );
}

#[test]
fn a_column_counts_characters_not_bytes() {
    let text = "\"ä\": x";
    let x = u32::try_from(text.find('x').unwrap()).unwrap();
    assert_eq!(Span { offset: x, len: 1 }.line_col(text), (1, 6));
}

#[test]
fn an_offset_past_the_end_is_the_end() {
    assert_eq!(Span { offset: 99, len: 0 }.line_col("ab\nc"), (2, 2));
}

/// A file that starts with a byte-order mark: the mark is no column of its first line, as no
/// editor shows it; spans are offsets into the file as written, the mark counted.
#[test]
fn a_byte_order_mark_is_no_column() {
    let text = "\u{feff}{\"a\": é1,\n \"b\": 2}";
    let at = |needle: &str| Span {
        offset: u32::try_from(text.find(needle).unwrap()).unwrap(),
        len: 1,
    };
    assert_eq!(at("{").line_col(text), (1, 1));
    // Columns are characters: `é` is one.
    assert_eq!(at("1").line_col(text), (1, 8));
    assert_eq!(at("\"b\"").line_col(text), (2, 2));
    // The mark itself, and an offset inside it, are the start of the line.
    assert_eq!(Span { offset: 0, len: 3 }.line_col(text), (1, 1));
    assert_eq!(Span { offset: 2, len: 1 }.line_col(text), (1, 1));
    // Only at the start of the text is it a mark.
    let inner = "ab\n\u{feff}c";
    let c = Span {
        offset: u32::try_from(inner.find('c').unwrap()).unwrap(),
        len: 1,
    };
    assert_eq!(c.line_col(inner), (2, 2));
}
