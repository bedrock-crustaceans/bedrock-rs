//! What the Minecraft Document reader refuses of a text a `JsonCpp` reader takes
//! ([`document_json_refusal`]), and the finding for content after the root value
//! ([`trailing_content_finding`]): the findings half of the text entry points, whose text half
//! is `bedrock_addon_json`'s.

use bedrock_addon_json::{JsonSlice, first_beyond_double, trailing_content};

use crate::diagnostic::codes as core_codes;
use crate::diagnostic::{Diagnostic, DiagnosticDetail, Location, Phase, Severity};
use bedrock_addon_json::{JsonPath, Span};

/// What `RapidJSON` refuses of `document` that a `JsonCpp` reader takes, for the Minecraft
/// Document reader: it parses iteratively, with comments and trailing commas allowed and
/// without stopping at the end of the root value, and on a parse error logs "Failed to parse
/// the Minecraft Document JSON: {}", an error in both of the game's log masks; the document
/// is not loaded. The two errors: a number no double holds (`RapidJSON`'s "number too big"
/// error) and content after the root (its "root not singular" error). The first in the text is
/// told, as `RapidJSON` stops there: a rejecting `MalformedInput` error with the game's text, on
/// the number or the content, at file offsets. `None` when the text has neither, and when the
/// parser does not read it (its syntax error is the parser's to tell).
pub fn document_json_refusal(document: JsonSlice<'_>) -> Option<Diagnostic> {
    let number = first_beyond_double(document.text);
    let trailing = trailing_content(document.text);
    let number_first = match (&number, trailing) {
        (Some(number), Some(tail)) => number.start < tail.offset as usize,
        (number, _) => number.is_some(),
    };
    let (message, start, len) = match (number, trailing) {
        (Some(number), _) if number_first => (DOCUMENT_NUMBER_TOO_BIG, number.start, number.len()),
        (_, Some(tail)) => (
            DOCUMENT_ROOT_NOT_SINGULAR,
            tail.offset as usize,
            tail.len as usize,
        ),
        _ => return None,
    };
    let offset = document.offset.saturating_add(start);
    let finding = Diagnostic::new(
        core_codes::DOCUMENT_JSON.with([message]),
        Severity::Error,
        Phase::Parse,
        Location::new(
            None,
            None,
            JsonPath::new(),
            Some(Span {
                offset: u32::try_from(offset).unwrap_or(u32::MAX),
                len: u32::try_from(len).unwrap_or(u32::MAX),
            }),
        ),
    );
    Some(finding.detail(DiagnosticDetail::Syntax(message.to_owned())))
}

/// `RapidJSON`'s text for a number too big for a double.
pub const DOCUMENT_NUMBER_TOO_BIG: &str = "Number too big to be stored in double.";
/// `RapidJSON`'s text for content after the document's root value.
pub const DOCUMENT_ROOT_NOT_SINGULAR: &str =
    "The document root must not be followed by other values.";

/// The message of [`trailing_content_finding`].
pub const TRAILING_CONTENT: &str = "content after the JSON value is ignored";

/// The finding for content after the root value of `document`: an information of the
/// crate's own on that content, at its file offset: the `JsonCpp` reader reads the root value,
/// skips the comments after it and returns without looking further, so it uses the file in
/// silence. The Minecraft Document reader refuses such a text instead (`RapidJSON`'s "root not
/// singular" error; the versioned load's own check). One per file: the
/// reader of the file's root raises it, not the readers of its slices.
pub fn trailing_content_finding(document: JsonSlice<'_>) -> Option<Diagnostic> {
    let span = trailing_content(document.text)?;
    let offset = u32::try_from(document.offset).unwrap_or(u32::MAX);
    Some(Diagnostic::new(
        core_codes::SYNTAX.with([TRAILING_CONTENT]),
        Severity::Info,
        Phase::Parse,
        Location::new(
            None,
            None,
            JsonPath::new(),
            Some(Span {
                offset: offset.saturating_add(span.offset),
                len: span.len,
            }),
        ),
    ))
}
