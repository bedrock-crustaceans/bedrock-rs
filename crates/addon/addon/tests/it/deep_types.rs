//! The document types of this crate that hold themselves and are read by the schema reader,
//! nested to `MAX_JSON_DEPTH` and a level past it, on a thread with a megabyte of stack: a script
//! type descriptor (`RawTypeDesc`, itself in a box: the most stack a level of any type here)
//! and a block's legacy event (`DeprecatedDefinitionEvent`, itself in a list).
//!
//! The typed read goes by a call for each level of the type: the first of them takes the most
//! stack a level of any type here takes in a debug build (see the margin test in
//! `bedrock_addon_core`'s `json/stack.rs`), and it overflowed a megabyte after a few
//! levels. The reader gives the read its stack.
//! Its own binary: an overflow aborts the process.

use bedrock_addon::families::block_server::component::DeprecatedDefinitionEvent;
use bedrock_addon::families::script::meta::TypeDescriptor;
use bedrock_addon::families::script::meta::model::script::RawTypeDesc;
use bedrock_addon::json::parse::FaultKind;
use bedrock_addon::json::{MAX_JSON_DEPTH, check_depth, from_str_jsonc, to_text};

/// The stack of the reading thread: half the default of a spawned thread.
const SMALL_STACK: usize = 1024 * 1024;

/// `run` on a thread with a megabyte of stack.
fn on_a_small_stack<T: Send + 'static>(run: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(run)
        .unwrap()
        .join()
        .expect("the read does not panic")
}

/// An `optional` of an `optional` …, `levels` objects deep.
fn descriptor(levels: usize) -> String {
    let open =
        r#"{"name": "optional", "is_bind_type": false, "is_errorable": false, "optional_type": "#;
    let bottom = r#"{"name": "int32", "is_bind_type": false, "is_errorable": false}"#;
    format!(
        "{}{bottom}{}",
        open.repeat(levels - 1),
        "}".repeat(levels - 1)
    )
}

/// A `sequence` in a `sequence` …, `levels` arrays and objects deep.
fn event(levels: usize) -> String {
    let turns = (levels - 1) / 2;
    // An object closes the nesting; an odd level more is an empty list in it.
    let bottom = if levels.is_multiple_of(2) {
        r#"{"sequence": []}"#
    } else {
        "{}"
    };
    format!(
        "{}{bottom}{}",
        r#"{"sequence": ["#.repeat(turns),
        "]}".repeat(turns)
    )
}

/// `text` read as a `T`: the JSON reads, then the type does.
fn read_as<T: bedrock_addon_core::schema::FromJson>(text: &str) -> Option<T> {
    bedrock_addon_core::schema::read_value(&from_str_jsonc(text).ok()?)
}

#[test]
fn the_texts_nest_as_deep_as_asked() {
    for levels in [1, 2, 3, MAX_JSON_DEPTH, MAX_JSON_DEPTH + 1] {
        for text in [descriptor(levels), event(levels)] {
            assert_eq!(check_depth(text.as_bytes(), levels), Ok(()), "{text}");
            assert!(check_depth(text.as_bytes(), levels - 1).is_err(), "{text}");
        }
    }
}

#[test]
fn a_type_descriptor_nested_to_the_limit_is_read_lowered_and_written() {
    for levels in [MAX_JSON_DEPTH - 1, MAX_JSON_DEPTH] {
        let depth = on_a_small_stack(move || {
            let text = descriptor(levels);
            let raw: RawTypeDesc = read_as(&text).expect("within the limit");
            TypeDescriptor::lower(&raw).expect("a descriptor of optionals");
            let written = to_text(&raw).expect("every member has a spelling");
            let again: RawTypeDesc = read_as(&written).expect("what was written");
            assert!(again == raw, "the descriptor written reads as another");
            let (mut at, mut depth) = (&raw, 1);
            while let Some(inner) = &at.optional_type {
                at = inner;
                depth += 1;
            }
            depth
        });
        assert_eq!(depth, levels);
    }
}

#[test]
fn a_legacy_event_nested_to_the_limit_is_read_and_written() {
    for levels in [MAX_JSON_DEPTH - 1, MAX_JSON_DEPTH] {
        let depth = on_a_small_stack(move || {
            let text = event(levels);
            let read: DeprecatedDefinitionEvent = read_as(&text).expect("within the limit");
            let written = to_text(&read).expect("every member has a spelling");
            let again: DeprecatedDefinitionEvent = read_as(&written).expect("what was written");
            assert!(again == read, "the event written reads as another");
            let (mut at, mut depth) = (&read, 1);
            while let Some(inner) = at.sequence.first() {
                at = inner;
                depth += 2;
            }
            depth
        });
        // An empty list at the bottom is a level the value does not show.
        assert_eq!(depth + usize::from(levels.is_multiple_of(2)), levels);
    }
}

#[test]
fn a_level_past_the_limit_is_an_error_for_both() {
    for levels in [MAX_JSON_DEPTH + 1, 1000, 100_000] {
        let refused = on_a_small_stack(move || {
            let (descriptor, event) = (descriptor(levels), event(levels));
            let descriptor = from_str_jsonc(&descriptor).err();
            let event = from_str_jsonc(&event).err();
            [descriptor, event].map(|error| error.map(|error| (error.kind, error.span.offset)))
        });
        // The bracket that opens the first level past the limit is the fault.
        let opening = [
            descriptor(levels)
                .match_indices('{')
                .nth(MAX_JSON_DEPTH)
                .map(|(at, _)| at),
            event(levels)
                .match_indices(['{', '['])
                .nth(MAX_JSON_DEPTH)
                .map(|(at, _)| at),
        ];
        for (error, opening) in refused.into_iter().zip(opening) {
            let (kind, offset) = error.expect("a text past the limit is refused");
            assert!(
                matches!(
                    kind,
                    FaultKind::UnexpectedChar {
                        ch: '{' | '[',
                        expected: "at most 128 levels of nested arrays and objects",
                    }
                ),
                "{kind:?}"
            );
            assert_eq!(Some(offset as usize), opening);
        }
    }
}
