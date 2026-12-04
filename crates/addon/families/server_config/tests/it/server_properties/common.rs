//! What the `server.properties` tests share: a fixture row's file read and its script keys,
//! files parsed from text, and findings as (code, severity, key).

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::fs;
use std::path::PathBuf;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_family_server_config::{PROPERTIES_FILE, ScriptProperties, ServerProperties};

pub use crate::expected::seen;

/// The server root of fixture `name`.
pub fn fixture(name: &str) -> PathBuf {
    crate::expected::fixture("server_properties", name)
}

/// The names of every `server.properties` fixture row.
pub fn rows() -> Vec<String> {
    crate::expected::rows("server_properties")
}

/// The `server.properties` of fixture `name`, its script keys, and the findings of both:
/// the parse's, then the script keys'.
pub fn read(name: &str) -> (ServerProperties, ScriptProperties, Diagnostics) {
    let bytes = fs::read(fixture(name).join(PROPERTIES_FILE)).unwrap();
    let properties = ServerProperties::parse(&bytes);
    let mut findings = properties.diagnostics().clone();
    let script = properties.script(&mut findings);
    (properties, script, findings)
}

/// `server.properties` parsed from `text`.
pub fn parse(text: &str) -> ServerProperties {
    ServerProperties::parse(text.as_bytes())
}

/// (key, value) of each entry.
pub fn entries(properties: &ServerProperties) -> Vec<(&str, &str)> {
    properties
        .entries
        .iter()
        .map(|entry| (entry.key.as_str(), entry.value.as_str()))
        .collect()
}

/// The script keys of `text` and what reading them said, as (code, severity, key).
pub fn script(text: &str) -> (ScriptProperties, Vec<(String, String, String)>) {
    let properties = parse(text);
    let mut findings = Diagnostics::default();
    let script = properties.script(&mut findings);
    let findings = seen(&findings)
        .into_iter()
        .map(|f| (f.code, f.severity, f.path))
        .collect();
    (script, findings)
}

/// The script keys of `text` and the findings of reading them.
pub fn script_findings(text: &str) -> (ScriptProperties, Diagnostics) {
    let properties = parse(text);
    let mut findings = Diagnostics::default();
    let script = properties.script(&mut findings);
    (script, findings)
}

/// A finding of ours: the server has no content-log line for reading `server.properties`
/// (BDS 1.26.52.3), so every note of the reader is an information.
pub fn info(code: &str, key: &str) -> (String, String, String) {
    (code.to_owned(), "info".to_owned(), key.to_owned())
}

/// An error the server prints for key `key`.
pub fn error(code: &str, key: &str) -> (String, String, String) {
    (code.to_owned(), "error".to_owned(), key.to_owned())
}
