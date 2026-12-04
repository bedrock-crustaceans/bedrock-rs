//! The crate-private half of the scanner pins of `tests/it/scanner_pins.rs`: the scanners of the
//! parser that are not public, over the same hostile texts
//! (`tests/fixtures/scanner_pins/texts.json`), compared with
//! `tests/fixtures/scanner_pins/private.txt` (what the scanners answer, built on `json::lex`). A
//! line changes only in the commit that changes the behaviour on purpose.

use std::fmt::Write as _;

/// The hostile texts, each with the name its lines are printed under: a short text is named by
/// its Rust spelling, a long one by what it is.
fn texts() -> Vec<(String, String)> {
    let file = include_str!("../tests/fixtures/scanner_pins/texts.json");
    let texts = crate::from_str(file).expect("the texts are JSON");
    let texts = texts
        .as_object()
        .expect("an object of the short and the long texts");
    let short = texts
        .get("texts")
        .and_then(|texts| texts.as_array())
        .expect("the short texts");
    let long = texts
        .get("deep")
        .and_then(|deep| deep.as_object())
        .expect("the long texts");
    let short = short.iter().map(|text| {
        let text = text.as_str().expect("a text").to_owned();
        (format!("{text:?}"), text)
    });
    let long = long
        .iter()
        .map(|(name, text)| (name.clone(), text.as_str().expect("a text").to_owned()));
    short.chain(long).collect()
}

fn pin(name: &str, text: &str, out: &mut String) {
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
    for (name, text) in texts() {
        pin(&name, &text, &mut out);
    }
    let expected = include_str!("../tests/fixtures/scanner_pins/private.txt");
    if std::env::var_os("SCANNER_PINS_PRINT").is_some() {
        print!("{out}");
    }
    assert!(
        out == expected,
        "the scanners answer differently (SCANNER_PINS_PRINT=1 prints what they answer)"
    );
}
