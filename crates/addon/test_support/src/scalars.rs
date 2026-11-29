//! The scalar tables: a document place read from every JSON type, one line per value.
//!
//! Each line pins what a load says (code, severity, path, span) and, when the document loads,
//! the document written back; the families' `scalars` tests compare the whole table with one
//! pinned text.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::{Content, Document, Rejected};

/// The values each member is read from.
pub const SCALAR_VALUES: &[&str] = &[
    "\"x\"",
    "\"5\"",
    "5",
    "0.5",
    "-1",
    "true",
    "null",
    "1e39",
    "18446744073709551616",
    "[]",
    "{}",
];

/// One line of a table: `written` (the document written back, or `None` when refused) and the
/// findings of the load.
#[must_use]
pub fn scalar_line(written: Option<&str>, diagnostics: &Diagnostics) -> String {
    let loaded = written.map_or("rejected".to_owned(), |text| {
        format!("loaded {}", text.lines().map(str::trim).collect::<String>())
    });
    let findings: Vec<String> = diagnostics
        .iter()
        .map(|d| {
            let span = d
                .location
                .span
                .map_or("-".to_owned(), |s| format!("{}+{}", s.offset, s.len));
            format!(
                "{} {:?} {} {span}",
                d.code.id(),
                d.severity,
                d.location.json_path
            )
        })
        .collect();
    format!("{loaded} [{}]", findings.join("; "))
}

/// The line of a document read: what loading gave.
#[must_use]
pub fn scalar_outcome<T: Content>(read: Result<Document<T>, Rejected>) -> String {
    match read {
        Ok(document) => scalar_line(
            Some(&document.to_json().unwrap_or_default()),
            document.diagnostics(),
        ),
        Err(rejected) => scalar_line(None, &rejected.diagnostics),
    }
}

/// The table of `places` (`@@` standing for the value) read at every value of
/// [`SCALAR_VALUES`]: `line` is the line of one document text.
#[must_use]
pub fn scalar_table<'a>(
    places: impl IntoIterator<Item = &'a (&'a str, &'a str)>,
    line: impl Fn(&str) -> String,
) -> String {
    let mut table = String::new();
    for (name, place) in places {
        for value in SCALAR_VALUES {
            let _ = writeln!(
                table,
                "{name} {value} => {}",
                line(&place.replace("@@", value))
            );
        }
    }
    table
}

/// Requires `table` to equal the pinned `expected`, printing the whole table when it differs.
#[track_caller]
pub fn assert_scalar_table(table: &str, expected: &str) {
    assert!(table == expected, "--- actual ---\n{table}--- end ---");
}
