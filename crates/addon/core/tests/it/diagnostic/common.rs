//! Findings the modules of `diagnostic` build their lists from.

use bedrock_addon_core::diagnostic::{
    Code, Diagnostic, Diagnostics, Location, Phase, Severity, codes,
};
use bedrock_addon_json::JsonPath;

pub(super) fn finding(code: Code, severity: Severity) -> Diagnostic {
    Diagnostic::new(code, severity, Phase::Validate, Location::default())
}

pub(super) fn friction_path() -> JsonPath {
    let mut path = JsonPath::new();
    path.push("minecraft:block");
    path.push("components");
    path.push("minecraft:friction");
    path
}

/// A warning, an error, an info and a second error, in that order.
pub(super) fn mixed_findings() -> Diagnostics {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(finding(
        Code::from(&codes::UNKNOWN_SOUND),
        Severity::Warning,
    ));
    diagnostics.push(finding(Code::from(&codes::INVALID_VALUE), Severity::Error));
    diagnostics.push(finding(Code::from(&codes::NO_SPLASHES), Severity::Info));
    diagnostics.push(finding(
        Code::from(&codes::MISSING_REQUIRED_FIELD),
        Severity::Error,
    ));
    diagnostics
}
