//! Numbers too large for their type: integers beyond 64 bits, floats beyond `f32`, and numbers no
//! double holds.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::{LoadOutcome, Loaded};

use crate::versioning::common::{load_toy, load_with, the_only_error, under_span};
use crate::versioning::toy::Toy;
use crate::versioning::toy_variants::Document;

/// The digit counts of the integers below: within a double's range and far beyond it.
const DIGITS: [usize; 4] = [20, 39, 40, 400];

/// A toy whose speed is `digits` nines and which holds their negative in a member the struct
/// does not read; the text and its load.
fn with_big_integers(digits: usize) -> (String, String, LoadOutcome<Toy>) {
    let big = "9".repeat(digits);
    let text = format!(
        r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}, "components": {{"toy:speed": {{"value": {big}}}}}, "unread": [-{big}]}}}}"#
    );
    let outcome = load_toy(&text);
    (big, text, outcome)
}

/// An integer too large for 64 bits is the double it spells, whatever its size: the
/// versioned load reads the file, and a member the struct does not read keeps a number.
#[test]
fn a_document_with_integers_beyond_64_bits_loads() {
    for digits in DIGITS {
        let (big, _, outcome) = with_big_integers(digits);
        assert!(
            matches!(outcome.value, Some(Loaded::Stable(_))),
            "{digits} digits: {:?}",
            outcome.diagnostics
        );
        assert!(
            outcome
                .diagnostics
                .iter()
                .all(|d| d.severity < Severity::Error),
            "{digits} digits: {:?}",
            outcome.diagnostics
        );
        let shown = format!("{:?}", outcome.value);
        assert!(!shown.contains(&format!("\"{big}\"")), "{shown}");
        assert!(!shown.contains(&format!("\"-{big}\"")), "{shown}");
    }
}

/// A float member holds the nearest `f32`; beyond it the largest finite one, with the
/// information of a clamped number on the token.
#[test]
fn a_float_member_beyond_f32_takes_the_largest_finite_float_with_an_information() {
    for digits in DIGITS {
        let (big, text, outcome) = with_big_integers(digits);
        let shown = format!("{:?}", outcome.value);
        let speed: f64 = big.parse().unwrap();
        #[allow(clippy::cast_possible_truncation)]
        let nearest = speed as f32;
        let speed = if nearest.is_infinite() {
            f32::MAX
        } else {
            nearest
        };
        assert!(shown.contains(&format!("value: {speed:?}")), "{shown}");
        let clamps: Vec<_> = outcome
            .diagnostics
            .iter()
            .filter(|d| d.code.id() == "core/invalid_value")
            .collect();
        assert_eq!(
            clamps.len(),
            usize::from(nearest.is_infinite()),
            "{clamps:?}"
        );
        if let Some(clamp) = clamps.first() {
            assert_eq!(clamp.severity, Severity::Info);
            assert_eq!(
                clamp.location.json_path.to_string(),
                "minecraft:toy/components/toy:speed/value"
            );
            let span = clamp.location.span.expect("on the token");
            assert_eq!(under_span(&text, span), big);
        }
    }
}

/// `RapidJSON` refuses a number no double holds, so a Minecraft Document holding one is
/// refused with "Failed to parse the Minecraft Document JSON: Number too big to be stored in
/// double." on the number.
#[test]
fn a_number_no_double_holds_refuses_a_minecraft_document() {
    for big in ["1e999".to_owned(), "-1E400".to_owned(), "9".repeat(400)] {
        let text = format!(
            r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}, "unread": [{big}]}}}}"#
        );
        let outcome = load_with::<Document>(&text, &LoadContext::detached());
        let code = the_only_error(&outcome);
        assert_eq!(
            code,
            codes::DOCUMENT_JSON.with(["Number too big to be stored in double."]),
            "`{big}`: {code:?}"
        );
        let error = outcome
            .diagnostics
            .iter()
            .find(|d| d.severity == Severity::Error)
            .unwrap();
        let span = error.location.span.expect("a span");
        assert_eq!(under_span(&text, span), big);
    }
}
