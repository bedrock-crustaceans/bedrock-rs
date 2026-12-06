//! The writer the derives emit (`ToJson`): the exact bytes of every form, the text writer and
//! the `Value` backend required to agree, and the cases where the writer made a decision, each
//! with its own test. This module holds the helpers and the toys several subjects share.
#![allow(
    dead_code,
    reason = "a field the writer leaves out (`skip`, `skip_write`, a marker) is held, never read"
)]

mod enums;
mod flatten;
mod floats;
mod structs;
mod unknown_members;
mod via;
mod write_with;

use bedrock_addon_json::{EncodeError, ToJson, Unrepresentable, Writing, to_text_with, to_value};
use bedrock_addon_json::{Extra, UnknownMembers};
use bedrock_addon_json::{Value, WriteStyle};
use bedrock_addon_macros::Json;

/// What the derived writer writes of `value`, on one line.
fn new<T: ToJson>(value: &T) -> String {
    new_with(value, Writing::REAL)
}

fn new_with<T: ToJson>(value: &T, writing: Writing) -> String {
    to_text_with(value, WriteStyle::COMPACT, writing).expect("the derived writer writes the value")
}

/// What the derived writer's value backend builds of `value`, written as text.
fn new_value<T: ToJson>(value: &T, writing: Writing) -> String {
    let built = to_value(value, writing).expect("the derived writer builds the value");
    new(&built)
}

/// The derived writer's text of `value`, required to be the value backend's too.
fn both_backends<T: ToJson>(value: &T) -> String {
    both_backends_with(value, Writing::REAL)
}

/// [`both_backends`] by `writing`.
fn both_backends_with<T: ToJson>(value: &T, writing: Writing) -> String {
    let text = new_with(value, writing);
    assert_eq!(new_value(value, writing), text, "the two backends differ");
    text
}

/// Where and why the derived writer refuses `value`, on both backends (required equal).
fn refusal<T: ToJson>(value: &T, writing: Writing) -> (String, Unrepresentable) {
    let text = to_text_with(value, WriteStyle::COMPACT, writing).map(|_| ());
    let built = to_value(value, writing).map(|_| ());
    assert_eq!(text, built, "the backends refuse differently");
    match text {
        Err(EncodeError::NotRepresentable { at, what }) => (at.to_string(), what),
        other => panic!("written: {other:?}"),
    }
}

/// A struct of a required and an optional member, flattened into several owners.
#[derive(Debug, Default, Json)]
struct Base {
    a: i32,
    b: Option<i32>,
}

/// An owner that flattens its type parameter.
#[derive(Debug, Json)]
struct Wrapper<O> {
    name: String,
    #[schema(flatten)]
    inner: O,
}

/// An internally tagged enum of every variant form, written alone and flattened.
#[derive(Debug, Json)]
#[schema(tag = "kind", rename_all = "snake_case")]
#[repr(u8)]
enum Kind {
    Plain,
    Sized { size: i32, label: Option<String> },
    Wrapped(Base),
    Deeper(Inner),
}

#[derive(Debug, Json)]
#[schema(tag = "inner")]
#[repr(u8)]
enum Inner {
    Leaf { v: i32 },
}

/// A struct that keeps the members no field takes, beside a flattened one and a marker.
#[derive(Debug, Default, Json)]
struct Kept {
    k: i32,
    absent: Option<i32>,
    #[schema(flatten)]
    base: Base,
    #[schema(skip)]
    marker: Extra,
    extra: UnknownMembers,
    after: i32,
}

fn kept(unknown: &[(&str, i64)]) -> Kept {
    Kept {
        k: 1,
        base: Base { a: 2, b: Some(3) },
        extra: unknown
            .iter()
            .map(|(k, v)| ((*k).to_owned(), Value::from(*v)))
            .collect(),
        after: 4,
        ..Kept::default()
    }
}
