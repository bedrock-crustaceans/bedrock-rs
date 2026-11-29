//! The text backend: the layout of a `WriteStyle`, the escapes of a string and the spelling of
//! a number.

use std::fmt::{self, Write as _};

use super::Scalar;
use crate::{Indent, WriteStyle};

/// The text written so far and how it is laid out.
#[derive(Debug)]
pub(super) struct Text {
    out: Vec<u8>,
    style: WriteStyle,
}

impl Text {
    pub(super) fn new(out: Vec<u8>, style: WriteStyle) -> Self {
        Self { out, style }
    }

    /// A line break and the indentation of `depth` levels, unless the style is compact.
    fn newline(&mut self, depth: usize) {
        match self.style.indent {
            Indent::Compact => {}
            Indent::Spaces(n) => {
                self.out.push(b'\n');
                self.out
                    .extend(std::iter::repeat_n(b' ', usize::from(n) * depth));
            }
            Indent::Tab => {
                self.out.push(b'\n');
                self.out.extend(std::iter::repeat_n(b'\t', depth));
            }
        }
    }

    /// The separator and indentation before the `count`th element of an array at `depth`.
    pub(super) fn element(&mut self, count: usize, depth: usize) {
        if count > 1 {
            self.out.push(b',');
        }
        self.newline(depth);
    }

    pub(super) fn open(&mut self, object: bool) {
        self.out.push(if object { b'{' } else { b'[' });
    }

    /// The `count`th key of an object at `depth`, with its separators.
    pub(super) fn key(&mut self, key: &str, count: usize, depth: usize) {
        if count > 1 {
            self.out.push(b',');
        }
        self.newline(depth);
        write_escaped(&mut self.out, key);
        self.out.push(b':');
        if self.style.indent != Indent::Compact {
            self.out.push(b' ');
        }
    }

    /// Closes an object or array of `count` members at `depth` (its parent's): an empty one
    /// on its line (`{}`), any other on a line of its own.
    pub(super) fn close(&mut self, object: bool, count: usize, depth: usize, _key: Option<&str>) {
        if count > 0 {
            self.newline(depth);
        }
        self.out.push(if object { b'}' } else { b']' });
    }

    pub(super) fn scalar(&mut self, scalar: &Scalar<'_>, _key: Option<&str>) {
        match *scalar {
            Scalar::Null => self.out.extend_from_slice(b"null"),
            Scalar::Bool(true) => self.out.extend_from_slice(b"true"),
            Scalar::Bool(false) => self.out.extend_from_slice(b"false"),
            Scalar::Str(text) => write_escaped(&mut self.out, text),
            Scalar::I64(n) => self.display(n),
            Scalar::U64(n) => self.display(n),
            Scalar::Wide(ref digits, _) => self.out.extend_from_slice(digits.as_bytes()),
            Scalar::Real(ref digits, _) => self.out.extend_from_slice(digits.as_str().as_bytes()),
            // Rust's `Debug` of a float is its shortest decimal that reads back, with `.0` on
            // a whole number and an exponent for a very large or small one.
            Scalar::F64(x) => {
                let _ = write!(Out(&mut self.out), "{x:?}");
            }
        }
    }

    fn display(&mut self, n: impl fmt::Display) {
        let _ = write!(Out(&mut self.out), "{n}");
    }

    /// The text, with the style's trailing newline.
    pub(super) fn finish(mut self) -> Vec<u8> {
        if self.style.trailing_newline {
            self.out.push(b'\n');
        }
        self.out
    }
}

/// `fmt::Write` into a byte buffer, which never fails.
struct Out<'o>(&'o mut Vec<u8>);

impl fmt::Write for Out<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

/// Appends `text` to `out` as a JSON string in its quotes: `"` and `\` escaped, the control
/// characters as `\n`, `\r`, `\t`, `\b`, `\f` or `\u00xx` (DEL too, as `\u007f`), every other
/// character as it is (no `\u` escape for a character outside ASCII).
pub fn write_escaped(out: &mut Vec<u8>, text: &str) {
    out.push(b'"');
    let bytes = text.as_bytes();
    let mut run = 0;
    for (at, &byte) in bytes.iter().enumerate() {
        let escape: &[u8] = match byte {
            b'"' => b"\\\"",
            b'\\' => b"\\\\",
            b'\n' => b"\\n",
            b'\r' => b"\\r",
            b'\t' => b"\\t",
            0x08 => b"\\b",
            0x0C => b"\\f",
            0x00..=0x1F | 0x7F => b"",
            _ => continue,
        };
        out.extend_from_slice(&bytes[run..at]);
        run = at + 1;
        if escape.is_empty() {
            let _ = write!(Out(out), "\\u{byte:04x}");
        } else {
            out.extend_from_slice(escape);
        }
    }
    out.extend_from_slice(&bytes[run..]);
    out.push(b'"');
}
