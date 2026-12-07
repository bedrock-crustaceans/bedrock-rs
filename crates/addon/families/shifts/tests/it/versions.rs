//! The `format_version` of a shifts document: the one slice there is, 1.26.20, read up to the
//! engine version.

use super::common::*;

fn at(version: &str) -> String {
    format!(
        r#"{{"format_version": {version}, "minecraft:shifts": {{"collections": [{}]}}}}"#,
        entry("a:b", &["x"])
    )
}

#[test]
fn the_slice_reads_from_1_26_20_to_the_engine() {
    for version in ["\"1.26.20\"", "\"1.26.60\"", "\"1.26.70\"", "[1, 26, 20]"] {
        let document = parse(&at(version))
            .unwrap_or_else(|rejected| panic!("{version}: {:#?}", lines(&rejected.diagnostics)));
        assert_eq!(document.collections.len(), 1, "{version}");
    }
}

/// The slice closes at the engine version: the first patch above it, and `"beta"`, have no parser.
#[test]
fn a_version_above_the_engine_or_beta_has_no_parser() {
    for version in ["\"1.26.71\"", "\"9999.9999.9999\"", "\"beta\""] {
        one_error(&rejected(&at(version)), "core/no_parser_for_version");
    }
}
