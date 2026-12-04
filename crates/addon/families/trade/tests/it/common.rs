//! Helpers of the trade-table tests.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_trade::{ItemList, Trade, TradeItem, TradeTable};

/// A third-party behaviour pack at the engine version.
pub fn cx() -> LoadContext {
    LoadContext::detached()
}

/// A fixture file under `tests/fixtures/`.
pub fn fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Loads `json` as a trade-table file.
pub fn load(json: &str) -> Result<Document<TradeTable>, Rejected> {
    TradeTable::parse(
        &PackPath::from_static("trading/test_trades.json"),
        json.as_bytes(),
        &cx(),
    )
}

/// Loads `json`, which must load.
#[track_caller]
pub fn loads(json: &str) -> Document<TradeTable> {
    match load(json) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Loads `json`, which must be rejected; its findings.
#[track_caller]
pub fn rejects(json: &str) -> Diagnostics {
    match load(json) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// A document with `format_version` `version` (none when `None`) and `tiers` as given.
pub fn doc(version: Option<&str>, tiers: &str) -> String {
    match version {
        Some(version) => format!(r#"{{"format_version": "{version}", "tiers": {tiers}}}"#),
        None => format!(r#"{{"tiers": {tiers}}}"#),
    }
}

/// The findings whose code is `name` at `severity`.
pub fn with<'a>(d: &'a Diagnostics, name: &str, severity: Severity) -> Vec<&'a Diagnostic> {
    d.iter()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .collect()
}

/// A finding of code `name` at `severity` at the path `path`.
#[track_caller]
pub fn found_at(d: &Diagnostics, name: &str, severity: Severity, path: &str) -> Diagnostic {
    with(d, name, severity)
        .into_iter()
        .find(|f| f.location.json_path.to_string() == path)
        .unwrap_or_else(|| panic!("no {name} {severity:?} at {path}: {}", summary(d)))
        .clone()
}

/// One line per finding: severity, code and path.
pub fn summary(d: &Diagnostics) -> String {
    use std::fmt::Write;
    d.iter().fold(String::new(), |mut out, f| {
        write!(
            out,
            "\n  {:?} {} at {}",
            f.severity,
            f.code.id(),
            f.location.json_path
        )
        .expect("writing to a String cannot fail");
        out
    })
}

/// The findings at info (the ones of ours).
pub fn infos(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.iter().filter(|f| f.severity == Severity::Info).collect()
}

/// The findings above info.
pub fn above_info(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.iter().filter(|f| f.severity > Severity::Info).collect()
}

/// The trade at `tier` / `group` / `trade`.
#[track_caller]
pub fn trade(table: &TradeTable, tier: usize, group: usize, index: usize) -> &Trade {
    &table.tiers[tier].groups[group].trades[index]
}

/// The items of a `wants` / `gives` entry.
pub fn items(list: &ItemList) -> &[TradeItem] {
    list.items()
}

/// A valid trade (JSON), with `extra` members (`"weight": 3, `).
pub fn a_trade(extra: &str) -> String {
    format!(
        r#"{{{extra}"wants": [{{"item": "minecraft:wheat"}}], "gives": [{{"item": "minecraft:emerald"}}]}}"#
    )
}

/// One tier (index 0, `total_exp_required` 0) with one group of `trades` (JSON members of the
/// group before `trades`, e.g. `"num_to_select": 1, `).
pub fn grouped(group: &str, trades: &[String]) -> String {
    format!(
        r#"[{{"total_exp_required": 0, "groups": [{{{group}"trades": [{}]}}]}}]"#,
        trades.join(",")
    )
}

/// One tier with flat `trades`.
pub fn flat(trades: &[String]) -> String {
    format!(r#"[{{"trades": [{}]}}]"#, trades.join(","))
}

/// The one finding of `d` above info.
#[track_caller]
pub fn only(d: &Diagnostics) -> &Diagnostic {
    let found = above_info(d);
    assert_eq!(found.len(), 1, "{}", summary(d));
    found[0]
}

/// The one finding of `d` at info: one of ours, nothing above it.
#[track_caller]
pub fn only_info(d: &Diagnostics) -> &Diagnostic {
    assert!(above_info(d).is_empty(), "{}", summary(d));
    let found = infos(d);
    assert_eq!(found.len(), 1, "{}", summary(d));
    found[0]
}

/// The one error of a stamped table of `tiers`: its code and path.
#[track_caller]
pub fn stamped_error(tiers: &str) -> (String, String) {
    let d = rejects(&doc(Some("1.21.30"), tiers));
    let errors = with(&d, "core/invalid_value", Severity::Error)
        .into_iter()
        .chain(with(&d, "core/invalid_type", Severity::Error))
        .chain(with(&d, "core/missing_required_field", Severity::Error))
        .collect::<Vec<_>>();
    assert_eq!(errors.len(), 1, "{}", summary(&d));
    assert_eq!(above_info(&d).len(), 1, "{}", summary(&d));
    (
        errors[0].code.id().to_owned(),
        errors[0].location.json_path.to_string(),
    )
}

/// A code name and a path, owned.
pub fn at(code: &str, path: &str) -> (String, String) {
    (code.to_owned(), path.to_owned())
}

/// One flat 1.21.30 tier whose one trade has `extra` members first (each ending in a comma).
pub fn cereal(extra: &str) -> String {
    doc(
        Some("1.21.30"),
        &format!(
            r#"[{{"total_exp_required": 0, "groups": [{{"trades": [{{{extra} "wants": [{{"item": "minecraft:wheat"}}], "gives": [{{"item": "minecraft:emerald"}}]}}]}}]}}]"#
        ),
    )
}

/// The same table with the root `format_version` written as `version` (JSON text).
pub fn with_version(version: &str) -> String {
    cereal("").replace(r#""1.21.30""#, version)
}

/// What loading `json` tells (`code Severity at path`), and the text the table is written as,
/// on one line. The written text has to load.
#[track_caller]
pub fn loaded_and_written(json: &str) -> (Vec<String>, String) {
    let document = loads(json);
    let told = document
        .diagnostics()
        .iter()
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    let written = document.to_json().expect("written");
    loads(&written);
    (
        told,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// A version-less table of one trade that wants `wants` and gives bread, with `rest` after its
/// `gives`, loaded and written ([`loaded_and_written`]).
#[track_caller]
pub fn one_trade_table(wants: &str, rest: &str) -> (Vec<String>, String) {
    loaded_and_written(&format!(
        r#"{{"tiers":[{{"trades":[{{"wants":[{wants}],"gives":[{{"item":"minecraft:bread"}}]{rest}}}]}}]}}"#
    ))
}

/// A legacy table whose item holds a `functions` and a `filters` blob.
pub const WITH_SIDE_CARS: &str = r#"{"tiers":[{"trades":[{"wants":[{"item":"minecraft:wheat","quantity":20,
    "functions":[{"function":"set_data","data":0}],
    "filters":{"test":"is_daytime","value":true}}],
    "gives":[{"item":"minecraft:emerald"}]}]}]}"#;
