//! The checks the game logs and keeps the rule for (kept errors): the identifier against the
//! file, the placement pass, and the runtime checks of the scatter parameters.

mod identifier;
mod placement_pass;
mod scatter;

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

#[test]
fn a_logged_and_kept_check_is_a_kept_error() {
    // Vanilla logs these at error level and keeps the rule: kept errors (the
    // document loads).
    let document = loads(&rule(
        "1.13.0",
        "nowhere_pass",
        Some(&distribution("-1", "0", "0", "0")),
    ));
    let found: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|f| {
            matches!(
                f.code.id(),
                "feature_rules/unknown_pass" | "feature_rules/iterations_negative"
            )
        })
        .collect();
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|f| f.severity == Severity::Error && f.kept)
    );
}
