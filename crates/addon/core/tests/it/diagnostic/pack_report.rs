//! `PackReport`, the findings of one pack: its fields and its summary.

use bedrock_addon_core::diagnostic::PackReport;
use bedrock_addon_core::load::{Place, RootId};
use bedrock_addon_core::pack_identity::{PackOrigin, PackPath, PackType};

use super::common::mixed_findings;

#[test]
fn a_pack_report_has_the_game_s_fields() {
    let report = report_at_memory_root();
    assert!(report.diagnostics.is_empty());
    assert!(!report.was_upgraded);
    assert!(!report.attempted_upgrade);
    assert_eq!(report.location.root, RootId::MEMORY);
    assert_eq!(report.required_base_game_version, None);
    assert_eq!(report.original_name, "");
    assert_eq!(report.original_version, "");
    assert_eq!(report.identity, None);
    assert_eq!(report.pack_type, PackType::Behavior);
    assert_eq!(report.pack_origin, PackOrigin::World);
}

#[test]
fn a_pack_report_without_findings_says_so() {
    let report = report_at_memory_root();
    assert!(!report.has_errors());
    assert!(report.diagnostics().is_empty());
    assert_eq!(report.summary().to_string(), "no findings");
}

#[test]
fn a_pack_report_s_summary_names_the_first_error() {
    let mut report = report_at_memory_root();
    report.diagnostics = mixed_findings();
    assert!(report.has_errors());
    assert_eq!(
        report.summary().to_string(),
        report.diagnostics().summary().to_string()
    );
    let first = report
        .diagnostics()
        .first_error()
        .expect("errors")
        .to_string();
    assert_eq!(report.summary().to_string(), first);
}

fn report_at_memory_root() -> PackReport {
    PackReport::new(
        Place {
            root: RootId::MEMORY,
            path: PackPath::ROOT,
        },
        PackType::Behavior,
        PackOrigin::World,
    )
}
