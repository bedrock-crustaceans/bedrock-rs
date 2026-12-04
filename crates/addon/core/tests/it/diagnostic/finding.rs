//! One finding: `Severity`'s order, `Diagnostic::new` and `Location::new`.

use bedrock_addon_core::diagnostic::{Code, Location, Phase, Severity, codes};
use bedrock_addon_json::Span;

use super::common::{finding, friction_path};

#[test]
fn severities_order_debug_info_warning_error() {
    assert!(Severity::Debug < Severity::Info);
    assert!(Severity::Info < Severity::Warning);
    assert!(Severity::Warning < Severity::Error);
    assert_eq!(
        [
            Severity::Error,
            Severity::Debug,
            Severity::Warning,
            Severity::Info
        ]
        .into_iter()
        .max(),
        Some(Severity::Error)
    );
}

#[test]
fn a_new_finding_has_no_detail() {
    let diagnostic = finding(Code::from(&codes::UNKNOWN_SOUND), Severity::Warning);
    assert_eq!(diagnostic.code, Code::from(&codes::UNKNOWN_SOUND));
    assert_eq!(diagnostic.severity, Severity::Warning);
    assert_eq!(diagnostic.phase, Phase::Validate);
    assert_eq!(diagnostic.location, Location::default());
    assert_eq!(diagnostic.detail, None);
}

#[test]
fn a_new_location_keeps_its_parts() {
    let span = Span { offset: 4, len: 2 };
    let location = Location::new(None, None, friction_path(), Some(span));
    assert_eq!(location.pack, None);
    assert_eq!(location.path, None);
    assert_eq!(location.json_path, friction_path());
    assert_eq!(location.span, Some(span));
}
