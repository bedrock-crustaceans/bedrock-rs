//! Characterization of the clamps (`clamp_tokens`, `clamp_text`, `clamp_non_finite`): over the hostile texts of
//! `bedrock_addon_json`'s `tests/fixtures/characterize_lex/texts.rs` (the same texts its
//! scanners are held to), printed one line per clamp and compared with
//! `fixtures/characterize_lex/public.txt`. Not a test of what is right: of what is. A line
//! changes only in the commit that changes the behaviour on purpose, and says so.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::read::{ClampPlan, Width, clamp_non_finite, clamp_text, clamp_tokens};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{JsonSlice, from_str_jsonc};

include!("../../json/tests/fixtures/characterize_lex/texts.rs");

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
fn characterize(name: &str, text: &str, out: &mut String) {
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
fn the_public_clamps_answer_as_they_did_before_the_fold() {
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
        "the clamps answer differently (CHARACTERIZE_LEX_PRINT=1 prints what they answer)"
    );
}
