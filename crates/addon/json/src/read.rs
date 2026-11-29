//! The text entry points over [`parse`](crate::parse::parse): a text as a [`Value`], with
//! comments ([`from_str_jsonc`]) or as plain JSON ([`from_str`]); where content follows the
//! root value ([`trailing_content`]); and where a number too big for a double is
//! ([`first_beyond_double`], [`exponent_beyond_double`]).

use crate::Span;
use crate::Value;
use crate::lex::{Kind, Lexer, Rules, scan};
use crate::parse::{Fault, Options, parse};

/// `text` as JSON with comments: the value, or the first syntax fault. What every pack file is
/// read as.
///
/// # Errors
///
/// The [`Fault`] of the first syntax error of the text.
pub fn from_str_jsonc(text: &str) -> Result<Value, Fault> {
    parse(text, Options::default()).map(|parsed| parsed.value)
}

/// `text` as plain JSON: a comment is a byte that starts no token.
///
/// # Errors
///
/// The [`Fault`] of the first syntax error of the text.
pub fn from_str(text: &str) -> Result<Value, Fault> {
    parse(text, Options::default().without_comments()).map(|parsed| parsed.value)
}

/// Where the content after the root value of `text` lies (JSON with comments): from its first
/// byte to the end of the text, trailing white space left out. Vanilla's reader stops at the
/// end of the root value and never looks at it, so the
/// file loads; `None` when nothing follows, and when the text is not one the parser takes.
pub fn trailing_content(text: &str) -> Option<Span> {
    let start = scan(text.as_bytes(), true).ok()?.trailing?;
    let len = text.get(start..)?.trim_end().len();
    Some(Span {
        offset: u32::try_from(start).ok()?,
        len: u32::try_from(len).ok()?,
    })
}

/// Where the first number token of `text` that reads as an infinity is, as `start..end`: one
/// walk of the tokens, strings and comments passed over. `None` when there is none, and for a
/// text the reader refuses before one.
pub fn first_beyond_double(text: &str) -> Option<std::ops::Range<usize>> {
    let mut lexer = Lexer::new(text.as_bytes(), Rules::strict(true));
    while let Some(token) = lexer.next_token().ok()? {
        if token.kind != Kind::Number {
            continue;
        }
        // The shortest spelling of a number beyond a double without an exponent has 309
        // digits.
        let number = text.get(token.range()).unwrap_or_default();
        if (number.len() >= 309 || number.contains(['e', 'E']))
            && number.parse::<f64>().is_ok_and(f64::is_infinite)
        {
            return Some(token.range());
        }
    }
    None
}

/// The numbers of `text` whose positive exponent is past `308` plus the digits of their
/// fraction: where `RapidJSON`'s number reader stops with its "number too big" error before it
/// has a value to compare, a finite one included (`0e999`, zero to a reader that computes it),
/// which [`first_beyond_double`] does not see. Each is the byte range of its token; strings
/// and comments are skipped, and the scan ends at a token the lexer refuses.
pub fn exponent_beyond_double(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut lexer = Lexer::new(text.as_bytes(), Rules::strict(true));
    let mut found = Vec::new();
    while let Ok(Some(token)) = lexer.next_token() {
        if token.kind != Kind::Number {
            continue;
        }
        let number = text.get(token.range()).unwrap_or_default();
        let Some((mantissa, exponent)) = number.split_once(['e', 'E']) else {
            continue;
        };
        if exponent.starts_with('-') {
            continue;
        }
        let fraction = mantissa
            .split_once('.')
            .map_or(0, |(_, digits)| digits.len());
        let exponent = exponent
            .trim_start_matches('+')
            .bytes()
            .fold(0_usize, |n, digit| {
                n.saturating_mul(10)
                    .saturating_add(usize::from(digit - b'0'))
            });
        if exponent > 308 + fraction {
            found.push(token.range());
        }
    }
    found
}

/// The offset of the first syntax fault of `text` (JSON with comments), where the reader
/// reports it; `None` when the text is read to the end of its root value. The text is read as
/// its tokens: nothing a target adds (a type, a member written twice) is a fault.
pub(crate) fn first_fault(text: &str) -> Option<usize> {
    parse(text, Options::default())
        .err()
        .map(|fault| fault.span.offset as usize)
}

#[cfg(test)]
mod tests {
    use super::exponent_beyond_double;

    /// The token of every number `RapidJSON`'s exponent rule refuses.
    fn refused(text: &str) -> Vec<&str> {
        exponent_beyond_double(text)
            .into_iter()
            .map(|range| &text[range])
            .collect()
    }

    #[test]
    fn an_exponent_past_308_and_the_fraction_s_digits_is_refused() {
        assert_eq!(
            refused("[0e999, 1e308, 1.5e309, 1.25e310, -2E+400, 1e-999, 7]"),
            ["0e999", "-2E+400"]
        );
    }

    #[test]
    fn strings_and_comments_hold_no_number() {
        let text = "{ \"a\": \"0e999 \\\" 1e999\", // 1e999\n /* 2e999 */ \"b\": 3e999 }";
        assert_eq!(refused(text), ["3e999"]);
    }
}
