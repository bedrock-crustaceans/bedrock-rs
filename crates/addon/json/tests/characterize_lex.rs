//! Characterization of the text scanners of the parser, built on one tokenizer
//! (`lex`): every public scanner over the hostile texts of
//! `fixtures/characterize_lex/texts.rs`, printed one line per scanner and compared with
//! `fixtures/characterize_lex/public.txt`. Not a
//! test of what is right: of what is. A line changes only in the commit that changes the
//! behaviour on purpose, and says so. The clamps over the same texts are core's
//! (the `tests/characterize_lex.rs` of the crate that owns them, which includes the same
//! `texts.rs`).

use std::borrow::Cow;
use std::fmt::Write as _;

use bedrock_addon_json::jsoncpp::lenient;
use bedrock_addon_json::parse::{Options, parse_slice};
use bedrock_addon_json::{
    JsonPath, JsonSlice, Prepared, Span, check_depth, last_wins, last_wins_except, scan,
};

/// The span of the value at `path` of `slice`: the parse tree's.
fn span_at(slice: JsonSlice<'_>, path: &JsonPath) -> Option<Span> {
    parse_slice(slice, Options::default()).ok()?.spans.at(path)
}

include!("fixtures/characterize_lex/texts.rs");

fn cow(text: Cow<'_, str>) -> String {
    match text {
        Cow::Borrowed(_) => "borrowed".to_owned(),
        Cow::Owned(text) if text.len() > 120 => format!("owned({} bytes)", text.len()),
        Cow::Owned(text) => format!("owned({text:?})"),
    }
}

fn path(steps: &[&str]) -> JsonPath {
    let mut path = JsonPath::new();
    for step in steps {
        match step.parse::<usize>() {
            Ok(index) => path.push_index(index),
            Err(_) => path.push(step),
        }
    }
    path
}

/// Every public scanner's answer for `text`, a line each.
fn characterize(name: &str, text: &str, out: &mut String) {
    let bytes = text.as_bytes();
    let _ = writeln!(out, "## {name}");
    let _ = writeln!(out, "scan(comments)    {:?}", scan(bytes, true));
    let _ = writeln!(out, "scan(no comments) {:?}", scan(bytes, false));
    let _ = writeln!(out, "check_depth(128)  {:?}", check_depth(bytes, 128));
    let _ = writeln!(out, "check_depth(3)    {:?}", check_depth(bytes, 3));
    let _ = writeln!(out, "last_wins         {}", cow(last_wins(text)));
    let _ = writeln!(
        out,
        "last_wins_except  {}",
        cow(last_wins_except(text, &["a", "k"]))
    );
    let _ = writeln!(out, "lenient.root_end  {:?}", lenient::root_end(text));
    let _ = writeln!(
        out,
        "lenient.trivia    {:?}",
        lenient::skip_trivia(bytes, 0)
    );
    let quote = text.find('"');
    let _ = writeln!(
        out,
        "lenient.string    {:?}",
        quote.map(|at| lenient::string_end(bytes, at))
    );
    let _ = writeln!(
        out,
        "prepared.blank    {:?}",
        Prepared::new(bytes).map(|prepared| prepared.is_blank())
    );
    let _ = writeln!(
        out,
        "opens_an_object   {:?}",
        JsonSlice::new(text).opens_an_object()
    );
    for steps in [&["a"][..], &["a", "0"], &["b"]] {
        let _ = writeln!(
            out,
            "span_at({})  {:?}",
            steps.join("/"),
            span_at(JsonSlice::new(text), &path(steps))
        );
    }
}

#[test]
fn the_public_scanners_answer_as_pinned() {
    let mut out = String::new();
    for text in TEXTS {
        characterize(&format!("{text:?}"), text, &mut out);
    }
    for (name, text) in deep_texts() {
        characterize(&name, &text, &mut out);
    }
    let expected = include_str!("fixtures/characterize_lex/public.txt");
    if std::env::var_os("CHARACTERIZE_LEX_PRINT").is_some() {
        print!("{out}");
    }
    assert!(
        out == expected,
        "the scanners answer differently (CHARACTERIZE_LEX_PRINT=1 prints what they answer)"
    );
}
