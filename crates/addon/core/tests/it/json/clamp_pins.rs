//! The clamps (`clamp_tokens`, `clamp_text`, `clamp_non_finite`) pinned: over the hostile texts
//! of `bedrock_addon_json`'s `tests/fixtures/scanner_pins/texts.json` (the same texts its
//! scanners are held to), printed one line per clamp and compared with
//! `fixtures/clamp_pins.txt`. Not a test of what is right: of what is. A line changes only in
//! the commit that changes the behaviour on purpose, and says so.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::read::{ClampPlan, Width, clamp_non_finite, clamp_text, clamp_tokens};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{JsonSlice, from_str, from_str_jsonc};
use bedrock_addon_test_support::fixture;

/// The hostile texts the JSON crate keeps, each with the name its lines are printed under: a
/// short text is named by its Rust spelling, a long one by what it is.
fn texts() -> Vec<(String, String)> {
    let path = fixture::of("json").join("scanner_pins/texts.json");
    let file = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let texts = from_str(&file).expect("the texts are JSON");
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

fn findings(d: &Diagnostics) -> String {
    d.iter()
        .map(|finding| {
            let span = finding.location.span.map_or("-".to_owned(), |span| {
                format!("{}+{}", span.offset, span.len)
            });
            format!(
                "{:?} {}@{span}",
                finding.severity, finding.location.json_path
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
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

/// The clamps' answer for `text`, a line each.
fn pin(name: &str, text: &str, out: &mut String) {
    let _ = writeln!(out, "## {name}");
    if text.len() > 200 {
        return;
    }
    let slice = JsonSlice { text, offset: 10 };
    let at = path(&["root"]);
    let float = |_: &[bedrock_addon_json::JsonPathSegment<'_>]| Some(Width::Float);
    for (label, first_kept_in) in [("clamp_tokens", &[][..]), ("clamp_tokens(a)", &["a"][..])] {
        let mut d = Diagnostics::default();
        let plan = ClampPlan::widths(&float).first_kept_in(first_kept_in);
        let clamped = clamp_tokens(slice, &plan, &at, &mut d);
        let _ = writeln!(
            out,
            "{label:<17} {:?} [{}]",
            clamped.map(|clamped| clamped.text),
            findings(&d)
        );
    }
    let mut d = Diagnostics::default();
    let clamped = clamp_tokens(slice, &ClampPlan::doubles(), &at, &mut d);
    let _ = writeln!(
        out,
        "clamp_double      {:?} [{}]",
        clamped.map(|clamped| clamped.text),
        findings(&d)
    );
    match from_str_jsonc(text) {
        Ok(mut value) => {
            let mut d = Diagnostics::default();
            let clamped = clamp_text(slice, &value, &float, &at, &mut d);
            let _ = writeln!(
                out,
                "clamp_text        {:?} [{}]",
                clamped.map(|clamped| clamped.text),
                findings(&d)
            );
            let clamped: Vec<String> = clamp_non_finite(&mut value, Some(slice))
                .into_iter()
                .map(|clamped| {
                    let span = clamped.span.map_or("-".to_owned(), |span| {
                        format!("{}+{}", span.offset, span.len)
                    });
                    format!("{}@{span}", clamped.path)
                })
                .collect();
            let _ = writeln!(out, "clamp_non_finite  {clamped:?}");
        }
        Err(_) => {
            let _ = writeln!(out, "(no value)");
        }
    }
}

#[test]
fn the_public_clamps_answer_as_pinned() {
    let mut out = String::new();
    for (name, text) in texts() {
        pin(&name, &text, &mut out);
    }
    let expected = include_str!("../../fixtures/clamp_pins.txt");
    if std::env::var_os("CLAMP_PINS_PRINT").is_some() {
        print!("{out}");
    }
    assert!(
        out == expected,
        "the clamps answer differently (CLAMP_PINS_PRINT=1 prints what they answer)"
    );
}
