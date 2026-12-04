//! Writing a rule back: a rule parsed, written and parsed again is equal, and the second write
//! is the first; unknown members are kept at their level. The strongest fixtures are the game's
//! own files, copied as shipped.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;

use crate::common::*;

/// Parses `text` at `path`, writes it, parses the output and writes again: the two values and
/// the two writes are equal. Returns the first write.
fn round_trip(path: &'static str, text: &str) -> String {
    let cx = LoadContext::detached();
    let first = load_at(path, text, &cx).unwrap_or_else(|r| panic!("{path}: {:#?}", r.diagnostics));
    let written = first.to_json().unwrap();
    let second =
        load_at(path, &written, &cx).unwrap_or_else(|r| panic!("{written}: {:#?}", r.diagnostics));
    assert_eq!(first.value(), second.value(), "{written}");
    assert_eq!(second.to_json().unwrap(), written);
    written
}

/// Parses `text` at the path its identifier names, writes it, reads the write back equal and
/// writes the same text again.
#[track_caller]
fn round_trips(name: &str, text: &str) {
    let cx = LoadContext::detached();
    let first = load(text, &cx).unwrap_or_else(|r| panic!("{name}: {:#?}", r.diagnostics));
    let written = first.to_json().unwrap();
    let second = load(&written, &cx).unwrap_or_else(|r| panic!("{written}: {:#?}", r.diagnostics));
    assert_eq!(first.value(), second.value(), "{name}: {written}");
    assert_eq!(second.to_json().unwrap(), written, "{name}");
}

#[test]
fn the_retail_files_round_trip() {
    for path in [SULFUR, DAPPLED] {
        let written = round_trip(path, &fixture(&format!("retail/{path}")));
        assert!(written.contains(r#""format_version": "1.26."#), "{written}");
    }
}

#[test]
fn every_form_round_trips_with_unknown_members_at_their_level() {
    let text = rule(
        "1.13.0",
        "surface_pass",
        Some(r#"{"iterations": {"expression": "2", "version": 0}, "scatter_chance": {"numerator": 1, "denominator": 3, "a": 1}, "coordinate_eval_order": "yxz", "x": {"distribution": "fixed_grid", "extent": ["v.a", 15], "step_size": 2, "grid_offset": 0, "b": 2}, "y": true, "z": "", "c": 3}"#),
    )
    .replace(r#""placement_pass": "surface_pass""#, r#""placement_pass": "surface_pass", "minecraft:biome_filter": {"all_of": [{"test": "has_biome_tag", "value": "a"}]}, "d": 4"#)
    .replace(r#""places_feature": "demo:feature""#, r#""places_feature": "demo:feature", "e": 5"#)
    .replace(r#""conditions""#, r#""f": 6, "conditions""#);
    let written = round_trip("feature_rules/test.json", &text);
    for member in [
        r#""a": 1"#,
        r#""b": 2"#,
        r#""c": 3"#,
        r#""d": 4"#,
        r#""e": 5"#,
        r#""f": 6"#,
    ] {
        assert!(written.contains(member), "{member}: {written}");
    }
}

#[test]
fn a_rule_without_distribution_writes_none() {
    let written = round_trip(
        "feature_rules/custom_feature_rule.json",
        &vanilla_input("without_distribution", "1.21.20"),
    );
    assert!(!written.contains("distribution"), "{written}");
    assert!(
        written.contains(r#""format_version": "1.21.20""#),
        "{written}"
    );
}

#[test]
fn the_engine_s_feature_rules_round_trip() {
    for name in ["main-1.json", "case-11.json"] {
        round_trips(name, &fixture(&format!("engine/{name}")));
    }
}

#[test]
fn the_engine_s_rule_template_without_distribution_round_trips() {
    for version in ["1.13.0", "1.21.20"] {
        round_trips(version, &engine_template(version));
    }
}

/// The style of the captures: one line, no spaces, no trailing newline.
const COMPACT: bedrock_addon_json::WriteStyle = bedrock_addon_json::WriteStyle {
    indent: bedrock_addon_json::Indent::Compact,
    trailing_newline: false,
};

/// The drop-4 rules whose `distribution` writes `scatter_chance` before `iterations`: the
/// writer puts the members in the struct's order (`iterations`, `scatter_chance`,
/// `coordinate_eval_order`, `x`, `y`, `z`), so these are written as the same JSON value, not
/// byte for byte.
const REORDERED: &[&str] = &[
    "overworld_underground_andesite_upper_feature.json",
    "overworld_underground_diorite_upper_feature.json",
    "overworld_underground_granite_upper_feature.json",
    "overworld_underground_intrusive_andesite_upper_feature.json",
    "overworld_underground_intrusive_diorite_upper_feature.json",
    "overworld_underground_intrusive_granite_upper_feature.json",
];

/// Every drop-4 rule round-trips: parse, write, parse the written text again, the same rule,
/// and the second write identical to the first; written in the captures' compact style, the
/// rule is the capture byte for byte.
#[test]
fn the_drop_4_rules_round_trip_to_the_capture() {
    let mut cx = LoadContext::detached();
    cx.is_base_game_pack = true;
    let mut names: Vec<_> = std::fs::read_dir(fixtures().join("experimental_y_2026_drop_4"))
        .expect("the drop 4 folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    names.sort();
    assert_eq!(names.len(), 51);
    let mut reordered: Vec<String> = Vec::new();
    for name in names {
        let name = name.to_string_lossy().into_owned();
        let capture = fixture(&format!("experimental_y_2026_drop_4/{name}"));
        let first = loads_with(&capture, &cx);
        let written = first.to_json().expect("written");
        let second = loads_with(&written, &cx);
        assert_eq!(first.value(), second.value(), "{name}: {written}");
        assert_eq!(second.to_json().expect("written again"), written, "{name}");
        let mut compact = Vec::new();
        second
            .value()
            .write_json(&mut compact, COMPACT)
            .expect("written compact");
        let compact = String::from_utf8(compact).expect("UTF-8");
        if compact != capture {
            // Not byte for byte: the same JSON value, members in the struct's order.
            let as_written: bedrock_addon_json::Value =
                bedrock_addon_json::from_str_jsonc(&compact).expect("JSON");
            let as_captured: bedrock_addon_json::Value =
                bedrock_addon_json::from_str_jsonc(&capture).expect("JSON");
            assert_eq!(as_written, as_captured, "{name}");
            reordered.push(name);
        }
    }
    assert_eq!(reordered, REORDERED);
}
