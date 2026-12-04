//! Corpus: the AI goals. Every goal of every vanilla entity file of `bedrock-samples`, read
//! strictly at or above the goal's typed version and leniently below it. Needs
//! `BEDROCK_ADDON_CORPUS`; skipped without it.

use std::path::{Path, PathBuf};

use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_json::Value;
use bedrock_addon_test_support::corpus;

use crate::common::goal::{RoundTrip, goals, parse};

/// One goal of a vanilla entity file.
struct VanillaGoal {
    /// The file's name.
    file: String,
    key: String,
    /// The goal's JSON text.
    json: String,
    /// Strict at or above the goal's typed version, lenient below it.
    mode: ConvertMode,
    round_trip: RoundTrip,
}

/// The format version `text` names, as three numbers (missing parts 0).
fn version(text: &str) -> (u16, u16, u16) {
    let mut parts = text.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Every `.json` file below `dir`.
fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            json_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "json") {
            out.push(path);
        }
    }
}

/// Each `(key, value)` of `components` and of every component group of an entity payload.
fn goal_entries(payload: &Value) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    let Some(payload) = payload.as_object() else {
        return out;
    };
    let mut sections = Vec::new();
    if let Some(components) = payload.get("components") {
        sections.push(components.clone());
    }
    if let Some(groups) = payload.get("component_groups").and_then(Value::as_object) {
        sections.extend(groups.iter().map(|(_, group)| group.clone()));
    }
    for section in sections {
        if let Some(section) = section.as_object() {
            for (key, value) in section {
                out.push((key.as_str().to_owned(), value.clone()));
            }
        }
    }
    out
}

/// Every typed goal of the vanilla entity files, or `None` (after the skip line) without the
/// corpus.
fn vanilla_goals(what: &str) -> Option<Vec<VanillaGoal>> {
    let Some(corpus) = std::env::var_os("BEDROCK_ADDON_CORPUS").map(PathBuf::from) else {
        corpus::skipped(what, corpus::not_set(corpus::CORPUS));
        return None;
    };
    let mut files = Vec::new();
    json_files(
        &corpus.join("bedrock-samples/behavior_pack/entities"),
        &mut files,
    );
    files.sort();
    assert!(!files.is_empty(), "the corpus has entity files");
    let goals = goals();
    let mut out = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).expect("the file reads");
        let text = text.trim_start_matches('\u{feff}');
        let Ok(document) = bedrock_addon_json::from_str_jsonc(text) else {
            continue;
        };
        let Some(document) = document.as_object() else {
            continue;
        };
        let doc_version = document
            .get("format_version")
            .and_then(Value::as_str)
            .map_or((1, 8, 0), version);
        let Some(payload) = document.get("minecraft:entity") else {
            continue;
        };
        let name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        for (key, value) in goal_entries(payload) {
            let Some((_, typed, round_trip)) = goals.iter().find(|(k, _, _)| *k == key) else {
                continue;
            };
            let mode = if doc_version >= *typed {
                ConvertMode::Strict
            } else {
                ConvertMode::Lenient
            };
            out.push(VanillaGoal {
                file: name.to_owned(),
                key,
                json: bedrock_addon_json::compact_text(&value).expect("the value writes"),
                mode,
                round_trip: *round_trip,
            });
        }
    }
    eprintln!("{} vanilla goals read", out.len());
    assert!(
        out.len() > 500,
        "the corpus holds vanilla goals ({})",
        out.len()
    );
    Some(out)
}

/// Every vanilla goal is kept with no finding but the unknown members of the older files, which
/// the lenient conversion keeps and reports.
#[test]
fn every_vanilla_goal_reads_without_a_finding() {
    let Some(goals) = vanilla_goals("the vanilla goals") else {
        return;
    };
    let mut problems = Vec::new();
    let mut unknown = Vec::new();
    for goal in &goals {
        let (value, d) = parse(&goal.key, &goal.json, goal.mode);
        if value.is_none() {
            problems.push(format!("{}: {} dropped", goal.file, goal.key));
        }
        for finding in &d {
            let lenient_unknown = matches!(goal.mode, ConvertMode::Lenient)
                && finding.code.id() == "core/unrecognized_field";
            let line = format!("{} {} {}", goal.file, goal.key, finding.location.json_path);
            if lenient_unknown {
                unknown.push(line);
            } else {
                problems.push(format!("{line}: {finding:?}"));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
    // Members of older vanilla files that the goal's typed struct does not have.
    assert_eq!(
        unknown,
        [
            "ocelot.json minecraft:behavior.leap_at_target target_dist",
            "parrot.json minecraft:behavior.random_fly avoid_damage_blocks",
            "parrot.json minecraft:behavior.random_fly y_offset",
            "witch.json minecraft:behavior.random_look_around look_distance",
        ]
    );
}

/// Every vanilla goal, written, reads back strictly without an error and writes the same text;
/// one read strictly reads back equal.
#[test]
fn every_vanilla_goal_reads_back_equal_after_writing() {
    let Some(goals) = vanilla_goals("the vanilla goals") else {
        return;
    };
    for goal in &goals {
        let kept = (goal.round_trip)(&goal.key, &goal.json, goal.mode);
        assert!(kept.is_some(), "{}: {} dropped", goal.file, goal.key);
    }
}
