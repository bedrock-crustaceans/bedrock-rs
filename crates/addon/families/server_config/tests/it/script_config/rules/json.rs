//! Where a finding about the text of a per-folder file points.

use bedrock_addon_json::Span;

use crate::script_config::common::{config, permissions};

#[test]
fn a_span_counts_from_the_start_of_the_file_the_bom_included() {
    let text = "\u{feff}{\"allowed_modules\": [5]}";
    let config = permissions("default", text);
    let finding = config.diagnostics().iter().next().unwrap();
    assert_eq!(finding.code.id(), "core/invalid_type");
    let offset = u32::try_from(text.find('5').unwrap()).unwrap();
    assert_eq!(finding.location.span, Some(Span { offset, len: 1 }));
}

#[test]
fn the_finding_about_text_after_the_root_points_at_that_text() {
    let config = config("permissions_text_after_the_root");
    let finding = config.diagnostics().iter().next().unwrap();
    assert_eq!(finding.code.id(), "core/syntax");
    assert_eq!(finding.location.span, Some(Span { offset: 43, len: 3 }));
}
