//! The crate-private half of `tests/characterize_lex.rs`: the scanners of the parser that are
//! not public, over the same hostile texts, compared with
//! `tests/fixtures/characterize_lex/private.txt` (what the scanners answer, built on
//! `json::lex`). A line changes only in the commit that changes the behaviour on purpose.

use std::fmt::Write as _;

include!("../tests/fixtures/characterize_lex/texts.rs");

fn characterize(name: &str, text: &str, out: &mut String) {
    let _ = writeln!(out, "## {name}");
    let _ = writeln!(
        out,
        "first_fault          {:?}",
        crate::read::first_fault(text)
    );
    let _ = writeln!(
        out,
        "first_beyond_double  {:?}",
        crate::first_beyond_double(text)
    );
}

#[test]
fn the_private_scanners_answer_as_pinned() {
    let mut out = String::new();
    for text in TEXTS {
        characterize(&format!("{text:?}"), text, &mut out);
    }
    for (name, text) in deep_texts() {
        characterize(&name, &text, &mut out);
    }
    let expected = include_str!("../tests/fixtures/characterize_lex/private.txt");
    if std::env::var_os("CHARACTERIZE_LEX_PRINT").is_some() {
        print!("{out}");
    }
    assert!(
        out == expected,
        "the scanners answer differently (CHARACTERIZE_LEX_PRINT=1 prints what they answer)"
    );
}
