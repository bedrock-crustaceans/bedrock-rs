//! The compile cache: one compile per text and version, its findings reported at every field.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::molang::{MolangCheck, Side};

use super::common::*;

#[test]
fn a_cached_pack_setting_expression_is_still_one_information() {
    // The cache holds the compiler's diagnostics; the override is applied per report.
    let check = MolangCheck::new();
    let cx = pack(1, 21, 130);
    for _ in 0..2 {
        let checked = check_with(
            &check,
            "query.get_pack_setting('ns:a') + query.get_pack_setting('ns:b')",
            &CEREAL,
            Side::Server,
            &cx,
        );
        let severities: Vec<Severity> = checked.diagnostics.iter().map(|d| d.severity).collect();
        assert_eq!(severities, [Severity::Info]);
    }
}

/// One invalid text checked at two fields by one check, with the check and its findings.
fn checked_at_two_fields() -> (MolangCheck, Diagnostics) {
    let check = MolangCheck::new();
    let cx = pack(1, 21, 100);
    let mut diagnostics = Diagnostics::default();
    for member in ["first", "second"] {
        check.check_source(
            &source("1 +", &cx),
            &CEREAL,
            Side::Server,
            &cx,
            &location(member),
            &mut diagnostics,
        );
    }
    (check, diagnostics)
}

#[test]
fn a_text_used_by_two_fields_is_reported_at_both() {
    let (_, diagnostics) = checked_at_two_fields();
    let paths: Vec<String> = diagnostics
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(paths, ["minecraft:toy/first", "minecraft:toy/second"]);
    assert_eq!(
        diagnostics.iter().next().unwrap().code,
        diagnostics.iter().nth(1).unwrap().code
    );
}

#[test]
fn a_text_used_by_two_fields_is_compiled_once() {
    let (check, _) = checked_at_two_fields();
    assert_eq!((check.cache().misses(), check.cache().hits()), (1, 1));
}

#[test]
fn two_packs_at_different_versions_share_no_entry() {
    let check = MolangCheck::new();
    let mut diagnostics = Diagnostics::default();
    for cx in [pack(1, 18, 20), pack(1, 21, 100)] {
        check.check_source(
            &source("v.a || v.b && v.c", &cx),
            &CEREAL,
            Side::Server,
            &cx,
            &location("field"),
            &mut diagnostics,
        );
    }
    assert_eq!((check.cache().len(), check.cache().hits()), (2, 0));
}
