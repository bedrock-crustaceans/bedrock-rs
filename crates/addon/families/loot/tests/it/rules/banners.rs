//! The findings of `set_banner_details`.

use crate::common::{
    F0, banners, findings, functions, load, load_fixture, path, summary, text, texts,
    with_functions,
};
use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Document;
use bedrock_addon_family_loot::{BannerType, LootTable};

/// The findings of `banner_limits.json` at its function number `index`.
fn limit_findings(table: &Document<LootTable>, index: usize) -> Vec<Diagnostic> {
    findings(table)
        .into_iter()
        .filter(|d| path(d).starts_with(&format!("pools/0/entries/0/functions/{index}")))
        .cloned()
        .collect()
}

#[test]
fn every_banner_function_of_the_limits_table_is_kept_with_four_findings() {
    let table = load_fixture("banner_limits.json");
    assert_eq!(functions(&table).len(), 4);
    assert_eq!(findings(&table).len(), 4, "{:?}", findings(&table));
}

#[test]
fn seven_patterns_are_an_error_and_the_first_six_are_kept() {
    let table = load_fixture("banner_limits.json");
    let patterns = banners(&table)[0].2.clone().unwrap();
    let names: Vec<String> = patterns.into_iter().map(|p| p.pattern).collect();
    assert_eq!(names, ["bo", "bri", "cre", "flo", "moj", "sku"]);
    let first = limit_findings(&table, 0);
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(first[0].code.id(), "loot/banner_max");
    assert_eq!(first[0].severity, Severity::Error);
    assert_eq!(path(&first[0]), "pools/0/entries/0/functions/0/patterns");
    assert_eq!(
        text(&first[0].code),
        "Banner exceeds maximum number of 6 patterns! Patterns given: 7"
    );
}

#[test]
fn patterns_on_a_non_default_banner_are_an_error_and_none_are_kept() {
    let table = load_fixture("banner_limits.json");
    let (banner_type, _, patterns) = banners(&table)[1].clone();
    assert_eq!(banner_type, Some(BannerType::IllagerCaptain));
    assert_eq!(patterns, None);
    let second = limit_findings(&table, 1);
    assert_eq!(second.len(), 1, "{second:?}");
    assert_eq!(second[0].code.id(), "loot/banner_non_default");
    assert_eq!(
        text(&second[0].code),
        "Non-default banner types cannot have custom patterns"
    );
}

#[test]
fn an_unknown_base_colour_is_an_error_printed_as_json_and_reads_as_white() {
    let table = load_fixture("banner_limits.json");
    assert_eq!(banners(&table)[2].1, None);
    let third = limit_findings(&table, 2);
    assert_eq!(third.len(), 1, "{third:?}");
    assert_eq!(third[0].code.id(), "loot/banner_base_color");
    assert_eq!(path(&third[0]), "pools/0/entries/0/functions/2/base_color");
    assert_eq!(
        text(&third[0].code),
        "Invalid banner base_color input: \"not_a_color\"\n"
    );
}

#[test]
fn a_pattern_of_an_unknown_colour_is_kept_as_white_with_an_error() {
    // The pattern names are kept as written and not checked, so `nope` is kept.
    let table = load_fixture("banner_limits.json");
    let patterns = banners(&table)[3].2.clone().unwrap();
    assert_eq!(patterns.len(), 2);
    assert_eq!(patterns[1].color, None);
    let fourth = limit_findings(&table, 3);
    assert_eq!(fourth.len(), 1, "{fourth:?}");
    assert_eq!(fourth[0].code.id(), "loot/banner_pattern_color");
    assert_eq!(
        path(&fourth[0]),
        "pools/0/entries/0/functions/3/patterns/1/color"
    );
    assert_eq!(
        text(&fourth[0].code),
        "Invalid color input in banner pattern \"plaid\"\n"
    );
}

#[test]
fn a_banner_type_that_is_no_type_is_an_error_printed_as_json() {
    let table = load(&with_functions(
        r#"{"function": "set_banner_details", "type": 2},
           {"function": "set_banner_details", "type": -1},
           {"function": "set_banner_details", "type": 1.0},
           {"function": "set_banner_details", "type": "captain"},
           {"function": "set_banner_details", "type": {"a": [true]}}"#,
    ));
    let found = findings(&table);
    assert!(found.iter().all(|d| d.code.id() == "loot/banner_type"
        && d.code.vanilla().is_some()
        && d.severity == Severity::Error));
    assert_eq!(
        texts(&found),
        [
            "Invalid banner type input: 2\n",
            "Invalid banner type input: -1\n",
            "Invalid banner type input: 1.0\n",
            "Invalid banner type input: \"captain\"\n",
            "Invalid banner type input: {\"a\":[true]}\n",
        ]
    );
    assert_eq!(path(found[0]), "pools/0/entries/0/functions/0/type");
}

#[test]
fn a_base_colour_that_is_no_colour_is_an_error_printed_as_json_and_reads_as_absent() {
    let table = load(&with_functions(
        r#"{"function": "set_banner_details", "base_color": 16},
           {"function": "set_banner_details", "base_color": -1},
           {"function": "set_banner_details", "base_color": 3.0},
           {"function": "set_banner_details", "base_color": "White"}"#,
    ));
    assert!(banners(&table).iter().all(|b| b.1.is_none()));
    assert_eq!(
        texts(&findings(&table)),
        [
            "Invalid banner base_color input: 16\n",
            "Invalid banner base_color input: -1\n",
            "Invalid banner base_color input: 3.0\n",
            "Invalid banner base_color input: \"White\"\n",
        ]
    );
}

#[test]
fn a_banner_type_that_is_not_the_default_is_told_when_patterns_come_with_it() {
    let table = load(&with_functions(
        r#"{"function": "set_banner_details", "type": 1, "patterns": []},
           {"function": "set_banner_details", "type": "nope", "patterns": [{"pattern": "bo"}]}"#,
    ));
    assert_eq!(
        summary(&table),
        [
            (
                "loot/banner_non_default",
                Severity::Error,
                format!("{F0}/patterns")
            ),
            (
                "loot/banner_type",
                Severity::Error,
                "pools/0/entries/0/functions/1/type".to_owned()
            ),
        ]
    );
}

#[test]
fn a_pattern_without_a_usable_name_is_told_with_the_game_s_text() {
    let table = load(&with_functions(
        r#"{"function": "set_banner_details", "patterns": [
            {"pattern": ""}, {}, 5, {"pattern": null}, {"pattern": 5}, {"pattern": "bo", "tint": 1}]}"#,
    ));
    let found = findings(&table);
    let nameless: Vec<_> = found
        .iter()
        .filter(|d| d.code.id() == "loot/banner_pattern" && d.code.vanilla().is_some())
        .collect();
    assert_eq!(nameless.len(), 4);
    assert!(
        nameless
            .iter()
            .all(|d| d.severity == Severity::Error
                && text(&d.code) == "Invalid banner pattern name: ")
    );
    let at: Vec<String> = nameless.iter().map(|d| path(d)).collect();
    assert_eq!(
        at,
        [
            format!("{F0}/patterns/0"),
            format!("{F0}/patterns/1"),
            format!("{F0}/patterns/2"),
            format!("{F0}/patterns/3"),
        ]
    );
}

#[test]
fn a_pattern_name_of_the_wrong_type_is_warned_as_the_wrong_type() {
    let table = load(&with_functions(
        r#"{"function": "set_banner_details", "patterns": [{"pattern": 5}]}"#,
    ));
    assert_eq!(
        summary(&table),
        [(
            "core/invalid_type",
            Severity::Info,
            format!("{F0}/patterns/0/pattern")
        )]
    );
}

#[test]
fn an_unknown_member_of_a_pattern_is_reported_at_information() {
    let table = load(&with_functions(
        r#"{"function": "set_banner_details", "patterns": [{"pattern": "bo", "tint": 1}]}"#,
    ));
    assert_eq!(
        summary(&table),
        [(
            "core/unrecognized_field",
            Severity::Info,
            format!("{F0}/patterns/0/tint")
        )]
    );
}

/// The game reads a banner `pattern` through `asString` with an empty default, so an absent
/// member, `null` and `""` are one case; the pattern lookup returns 0 for it, and the branch
/// logs and returns, appending nothing. Each shape is one kept error and no pattern.
#[test]
fn a_nameless_banner_pattern_is_dropped_with_one_kept_error() {
    for entry in [
        r#"{"color": "red"}"#,
        r#"{"pattern": null}"#,
        r#"{"pattern": ""}"#,
    ] {
        let table = load(&with_functions(&format!(
            r#"{{"function": "set_banner_details", "patterns": [{entry}]}}"#
        )));
        let read = banners(&table);
        let count = read[0].2.as_ref().map_or(0, Vec::len);
        assert_eq!(
            count, 0,
            "{entry}: the game appends no pattern: {:?}",
            read[0].2
        );
        let found = findings(&table);
        assert_eq!(found.len(), 1, "{entry}: {found:?}");
        let error = &found[0];
        assert!(
            error.severity == Severity::Error
                && error.kept
                && text(&error.code) == "Invalid banner pattern name: ",
            "{entry}: {error:?}"
        );
    }
}
