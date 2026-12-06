//! Constructors filling the arguments of one definition of [`codes`](super::codes) each.

use super::codes;
use bedrock_addon_core::diagnostic::Code;

pub(super) fn required(field: &str) -> Code {
    codes::REQUIRED.with([field.to_owned()])
}

pub(super) fn larger_version(field: &str, current: i32, value: i32) -> Code {
    codes::LARGER_VERSION.with([field.to_owned(), current.to_string(), value.to_string()])
}

pub(super) fn smaller_version(field: &str, current: i32, value: i32) -> Code {
    codes::SMALLER_VERSION.with([field.to_owned(), current.to_string(), value.to_string()])
}

pub(super) fn not_an_integer(field: &str) -> Code {
    codes::NOT_AN_INTEGER.with([field.to_owned()])
}

pub(super) fn invalid_value(field: &str, value: i32, min: i32, max: i32) -> Code {
    codes::INVALID_VALUE.with([
        field.to_owned(),
        value.to_string(),
        min.to_string(),
        max.to_string(),
    ])
}

pub(super) fn three_elements(field: &str) -> Code {
    codes::THREE_ELEMENTS.with([field.to_owned()])
}

pub(super) fn negative(field: &str) -> Code {
    codes::NEGATIVE.with([field.to_owned()])
}

pub(super) fn two_arrays(field: &str, version: i32, count: usize) -> Code {
    codes::TWO_ARRAYS.with([field.to_owned(), version.to_string(), count.to_string()])
}

pub(super) fn one_or_two_arrays(field: &str, count: usize) -> Code {
    codes::ONE_OR_TWO_ARRAYS.with([field.to_owned(), count.to_string()])
}

pub(super) fn first_array(field: &str) -> Code {
    codes::FIRST_ARRAY.with([field.to_owned()])
}

pub(super) fn same_size(field: &str) -> Code {
    codes::SAME_SIZE.with([field.to_owned()])
}

pub(super) fn volume(field: &str, size: &str) -> Code {
    codes::VOLUME.with([field.to_owned(), size.to_owned()])
}

pub(super) fn compound_elements(field: &str) -> Code {
    codes::COMPOUND_ELEMENTS.with([field.to_owned()])
}

pub(super) fn invalid_block(index: usize) -> Code {
    codes::INVALID_BLOCK.with([index.to_string(), "block_palette".to_owned()])
}

pub(super) fn not_a_number(field: &str, key: &str) -> Code {
    codes::NOT_A_NUMBER.with([field.to_owned(), key.to_owned()])
}

pub(super) fn compound_value(field: &str, key: &str) -> Code {
    codes::COMPOUND_VALUE.with([field.to_owned(), key.to_owned()])
}

pub(super) fn compound_field(field: &str) -> Code {
    codes::COMPOUND_FIELD.with([field.to_owned()])
}

pub(super) fn list_field(field: &str) -> Code {
    codes::LIST_FIELD.with([field.to_owned()])
}

pub(super) fn compound_at(index: usize, field: &str) -> Code {
    codes::COMPOUND_AT.with([index.to_string(), field.to_owned()])
}

pub(super) fn invalid_entity(index: usize) -> Code {
    codes::INVALID_ENTITY.with([index.to_string(), "entities".to_owned()])
}

pub(super) fn not_namespaced(id: &str) -> Code {
    codes::NOT_NAMESPACED.with([id.to_owned()])
}
