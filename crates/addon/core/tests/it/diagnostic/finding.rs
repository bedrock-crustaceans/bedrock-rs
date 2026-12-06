//! One finding: `Severity`'s order.

use bedrock_addon_core::diagnostic::Severity;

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
