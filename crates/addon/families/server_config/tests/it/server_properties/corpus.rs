//! The `server.properties` of the dedicated server the game ships (`BEDROCK_ADDON_CORPUS`):
//! without the variable each test prints that it was skipped.

use bedrock_addon_family_server_config::{ScriptProperties, ServerProperties};
use bedrock_addon_test_support::corpus;

use crate::server_properties::common::parse;

#[test]
fn the_shipped_file_parses_without_a_finding() {
    let Some(corpus) = std::env::var_os("BEDROCK_ADDON_CORPUS") else {
        corpus::skipped(
            "the shipped server.properties",
            corpus::not_set(corpus::CORPUS),
        );
        return;
    };
    let path = std::path::Path::new(&corpus).join("bds-1.26.36.1/server.properties");
    let properties = ServerProperties::parse(&std::fs::read(path).unwrap());
    let mut findings = properties.diagnostics().clone();
    let script = properties.script(&mut findings);
    assert!(findings.is_empty(), "{findings:?}");
    // The script keys the file sets are set to their defaults; the rest are commented out.
    assert_eq!(script, ScriptProperties::default());
    // 41 lines set a key; `level-seed=` has no value and is not applied.
    assert_eq!(properties.entries.len(), 40);
    assert_eq!(properties.get("level-seed"), None);
    assert_eq!(properties.get("server-name"), Some("Dedicated Server"));
}

#[test]
fn every_key_of_the_shipped_file_is_known() {
    let Some(corpus) = std::env::var_os("BEDROCK_ADDON_CORPUS") else {
        corpus::skipped(
            "the keys of the shipped server.properties",
            corpus::not_set(corpus::CORPUS),
        );
        return;
    };
    let path = std::path::Path::new(&corpus).join("bds-1.26.36.1/server.properties");
    let text = std::fs::read_to_string(path).unwrap();
    // A key is set (`key=value`) or commented out (`#key=value`, `# key=value`); prose
    // never has a `=` right after its first word.
    let mut keys = std::collections::BTreeSet::new();
    for line in text.lines() {
        let line = line
            .strip_prefix('#')
            .map_or(line, |rest| rest.strip_prefix(' ').unwrap_or(rest));
        if let Some((key, _)) = line.split_once('=')
            && !key.is_empty()
            && key
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            keys.insert(key);
        }
    }
    assert_eq!(keys.len(), 66);
    let unknown: Vec<&str> = keys
        .into_iter()
        .filter(|key| !parse(&format!("{key}=x\n")).diagnostics().is_empty())
        .collect();
    assert_eq!(unknown, <[&str; 0]>::default());
}
