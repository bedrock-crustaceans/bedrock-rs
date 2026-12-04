//! The writer: the layout of its text, its numbers, the one-line spelling of a `Value`, the
//! value backend beside the text one, and the nesting it writes on a small stack.

mod backends;
mod compact;
mod depth;
mod numbers;
mod style;

use bedrock_addon_json::{Indent, ToJson, WriteStyle, Writing, write_text};

const COMPACT: WriteStyle = WriteStyle {
    indent: Indent::Compact,
    trailing_newline: false,
};

/// `value` on one line, without a trailing newline, floats as reals.
fn compact<T: ToJson>(value: &T) -> String {
    let mut out = Vec::new();
    write_text(value, &mut out, COMPACT, Writing::REAL).unwrap();
    String::from_utf8(out).unwrap()
}
