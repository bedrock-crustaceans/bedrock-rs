//! The writer on a small stack: a value nested to `MAX_JSON_DEPTH` is spelt on a thread with a
//! megabyte of stack, the stack of a spawned thread on some hosts, and a level more is refused.

use bedrock_addon_json::{
    EncodeError, MAX_JSON_DEPTH, Unrepresentable, Value, compact_text, from_str_jsonc,
};

/// The stack of the thread the cases run on.
const SMALL_STACK: usize = 1024 * 1024;

/// The opening of level `level` (from 0) of a mix of both containers.
fn mixed(level: usize) -> &'static str {
    if level.is_multiple_of(2) {
        "{\"a\":"
    } else {
        "["
    }
}

/// The text nested `levels` deep around the number 7.
fn nest(levels: usize, open: fn(usize) -> &'static str) -> String {
    let mut text = String::new();
    for level in 0..levels {
        text.push_str(open(level));
    }
    text.push('7');
    for level in (0..levels).rev() {
        text.push(if open(level).starts_with('[') {
            ']'
        } else {
            '}'
        });
    }
    text
}

/// 7 in `levels` arrays, built without a call for each.
fn arrays(levels: usize) -> Value {
    let mut value = Value::from(7u64);
    for _ in 0..levels {
        value = Value::Array(vec![value]);
    }
    value
}

/// Runs `case` on a thread with a megabyte of stack.
fn on_a_small_stack(case: fn()) {
    std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(case)
        .unwrap()
        .join()
        .unwrap();
}

/// A `Value` is written at the limit on a megabyte of stack: a writer that called itself for
/// each level would take the megabyte at some 80.
#[test]
fn a_value_is_spelt_to_the_limit_on_a_megabyte_of_stack() {
    on_a_small_stack(|| {
        for levels in [1, 64, MAX_JSON_DEPTH - 1, MAX_JSON_DEPTH] {
            let text = compact_text(&arrays(levels)).unwrap();
            assert_eq!(
                text,
                format!("{}7{}", "[".repeat(levels), "]".repeat(levels))
            );
        }
        let text = nest(MAX_JSON_DEPTH, mixed);
        let value = from_str_jsonc(&text).unwrap();
        let spelt = compact_text(&value).unwrap();
        assert_eq!(spelt, text);
    });
}

/// A `Value` past the limit is refused at the array that would be open inside 128 others.
#[test]
fn a_value_past_the_limit_is_refused_at_the_array_past_it() {
    on_a_small_stack(|| {
        for levels in [MAX_JSON_DEPTH + 1, MAX_JSON_DEPTH + 2, 1000] {
            match compact_text(&arrays(levels)) {
                Err(EncodeError::NotRepresentable { at, what }) => {
                    assert_eq!(what, Unrepresentable::TooDeep, "{levels} arrays");
                    // The array that would be open inside 128 others.
                    assert_eq!(at.to_string(), vec!["0"; MAX_JSON_DEPTH].join("/"));
                }
                other => panic!("{levels} arrays: {other:?}"),
            }
        }
    });
}

/// A scalar has no level, and a wide value is not a deep one.
#[test]
fn a_scalar_and_a_wide_value_are_spelt_whole() {
    on_a_small_stack(|| {
        assert_eq!(compact_text(&Value::from(7u64)).unwrap(), "7");
        let wide = from_str_jsonc(r#"{"a": [1, [2], {"b": []}], "c": {"d": 1.0}}"#);
        assert_eq!(
            compact_text(&wide.unwrap()).unwrap(),
            r#"{"a":[1,[2],{"b":[]}],"c":{"d":1}}"#
        );
    });
}
