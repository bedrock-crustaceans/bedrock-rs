//! How the text backend lays a document out.

/// How the text backend lays the text out; default two spaces and a trailing newline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WriteStyle {
    /// The indentation per level.
    pub indent: Indent,
    /// End the text with a newline.
    pub trailing_newline: bool,
}

impl Default for WriteStyle {
    fn default() -> Self {
        Self {
            indent: Indent::Spaces(2),
            trailing_newline: true,
        }
    }
}

impl WriteStyle {
    /// Everything on one line, without spaces and without a trailing newline.
    pub const COMPACT: Self = Self {
        indent: Indent::Compact,
        trailing_newline: false,
    };
}

/// The indentation of written JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Indent {
    /// One member or element per line, indented by this many spaces per level.
    Spaces(u8),
    /// One member or element per line, indented by a tab per level.
    Tab,
    /// Everything on one line, without spaces.
    Compact,
}
