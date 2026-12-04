//! The text scanners of the parser, built on one tokenizer (`lex`), pinned: every public
//! scanner over the hostile texts of `fixtures/scanner_pins/texts.json`, printed one line
//! per scanner and compared with `fixtures/scanner_pins/public.txt`. Not a test of what is
//! right: of what is. A line changes only in the commit that changes the behaviour on purpose,
//! and says so. The clamps over the same texts are core's, pinned by core's tests.

use std::borrow::Cow;
use std::fmt::Write as _;

use bedrock_addon_json::jsoncpp::lenient;
use bedrock_addon_json::parse::{Options, parse_slice};
use bedrock_addon_json::{
    JsonPath, JsonSlice, Prepared, Span, check_depth, from_str, last_wins, last_wins_except, scan,
};

/// The span of the value at `path` of `slice`: the parse tree's.
fn span_at(slice: JsonSlice<'_>, path: &JsonPath) -> Option<Span> {
    parse_slice(slice, Options::default()).ok()?.spans.at(path)
}

/// The hostile texts, each with the name its lines are printed under: a short text is named by
/// its Rust spelling, a long one by what it is.
fn texts() -> Vec<(String, String)> {
    let file = include_str!("../fixtures/scanner_pins/texts.json");
    let texts = from_str(file).expect("the texts are JSON");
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
fn pin(name: &str, text: &str, out: &mut String) {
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
    for (name, text) in texts() {
        pin(&name, &text, &mut out);
    }
    let expected = include_str!("../fixtures/scanner_pins/public.txt");
    if std::env::var_os("SCANNER_PINS_PRINT").is_some() {
        print!("{out}");
    }
    assert!(
        out == expected,
        "the scanners answer differently (SCANNER_PINS_PRINT=1 prints what they answer)"
    );
}
