//! What the tests share: reading a value as the crate's schema reads it, writing it back, and a
//! test `Description` that declares the shared members as a family does.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::schema::{FromJson, Schema, read_value};
use bedrock_addon_core::version::SemVersion;
use bedrock_addon_core::versioning::write_payload;
use bedrock_addon_json::{Value, compact_text, from_str_jsonc};
use bedrock_addon_shared_visual::{HasVisuals, SharedDescription, VisualSlots, Visuals};

pub fn parse<T: FromJson>(json: &str) -> T {
    read(json).unwrap_or_else(|| panic!("{json} parses"))
}

/// `json` read as a `T`, or `None` when the JSON or the type refuses it.
pub fn read<T: FromJson>(json: &str) -> Option<T> {
    read_value(&from_str_jsonc(json).ok()?)
}

pub fn write<T: bedrock_addon_json::ToJson>(value: &T) -> String {
    compact_text(&write_payload(value).unwrap()).unwrap()
}

pub fn sem(text: &str) -> SemVersion {
    SemVersion::parse(text).unwrap()
}

/// The texts of a `Vec<String>` member.
pub fn strings(list: Option<&Vec<String>>) -> Vec<&str> {
    list.map_or_default(|list| list.iter().map(String::as_str).collect())
}

pub fn expression(value: Option<&Molang>) -> Option<&str> {
    match value {
        Some(Molang::Expr(source)) => Some(source.as_str()),
        _ => None,
    }
}

/// A client entity's `description`, as a family declares it over the shared member set.
#[derive(Clone, Debug, Default, PartialEq, Schema)]
pub struct Description {
    pub identifier: String,
    pub min_engine_version: Option<Value>,
    #[schema(flatten, default)]
    pub slots: VisualSlots,
}

// The tests read and build the shared members as the description's own.
impl std::ops::Deref for Description {
    type Target = VisualSlots;

    fn deref(&self) -> &VisualSlots {
        &self.slots
    }
}

impl std::ops::DerefMut for Description {
    fn deref_mut(&mut self) -> &mut VisualSlots {
        &mut self.slots
    }
}

impl SharedDescription for Description {
    fn slots_mut(&mut self) -> &mut VisualSlots {
        &mut self.slots
    }
}

impl HasVisuals for Description {
    fn visuals(&self) -> Visuals<'_> {
        self.slots.visuals()
    }
}

pub fn description(json: &str) -> Description {
    parse(json)
}
