//! The JSON layer's two writer backends against core's parser: the `Value` the value backend
//! builds is the one parsing the text backend's output gives, int / real tags included, compared
//! as the text each writes.

use bedrock_addon_json::{ToJson, WriteStyle, Writing, to_text_with, to_value};
use bedrock_addon_json::{Value, from_str_jsonc};
use indexmap::IndexMap;

/// `value` on one line, numbers by their tags (a real keeps its `.0`).
fn spelled(value: &Value) -> String {
    to_text_with(value, WriteStyle::COMPACT, Writing::REAL).unwrap()
}

/// The text of `value` under `writing`, parsed, against its value backend's `Value`.
fn agrees<T: ToJson + ?Sized>(value: &T, writing: Writing) -> Result<(), String> {
    let text = to_text_with(value, WriteStyle::default(), writing).unwrap();
    let parsed = from_str_jsonc(&text).unwrap();
    let built = to_value(value, writing).unwrap();
    if spelled(&parsed) == spelled(&built) {
        Ok(())
    } else {
        Err(format!(
            "text {text:?} parses as {}, the value backend built {}",
            spelled(&parsed),
            spelled(&built)
        ))
    }
}

#[test]
fn the_value_backend_builds_what_the_text_parses_as() {
    let mut members = IndexMap::new();
    members.insert("tenth", 0.1_f32);
    members.insert("whole", 3.0);
    members.insert("negative zero", -0.0);
    members.insert("tiny", 1e-40);
    members.insert("huge", f32::MAX);
    for writing in [Writing::REAL, Writing::WHOLE] {
        agrees(&members, writing).unwrap();
        agrees(
            &(i64::MIN, u64::MAX, i128::MIN, u128::MAX, -0.0_f64),
            writing,
        )
        .unwrap();
        agrees(&vec!["a\"\\\u{1}é", ""], writing).unwrap();
        agrees(&vec![Some(true), None], writing).unwrap();
    }
}

#[test]
fn every_f32_of_a_spread_reads_back_as_the_value_backend_holds_it() {
    let mut failures = Vec::new();
    // Every 16411th bit pattern, finite ones only: each exponent, many mantissas.
    for bits in (0..=u32::MAX).step_by(16_411) {
        let x = f32::from_bits(bits);
        if !x.is_finite() {
            continue;
        }
        for writing in [Writing::REAL, Writing::WHOLE] {
            if let Err(why) = agrees(&x, writing) {
                failures.push(why);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
