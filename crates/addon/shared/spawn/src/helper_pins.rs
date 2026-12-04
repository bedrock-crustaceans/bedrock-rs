//! Golden values of the crate's finding helpers, each built by hand the long way
//! (`Diagnostic::new`): the helpers are written over core's builder and must give exactly these.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{
    Class, Code, CodeDef, Diagnostic, Diagnostics, Kind, Location, Phase, Severity,
};
use bedrock_addon_json::JsonPath;

fn at() -> JsonPath {
    JsonPath::of_keys(["a", "b"])
}

fn code() -> Code {
    Code::from(&core_codes::INVALID_VALUE)
}

/// The finding of `code` the long way.
fn long(severity: Severity, phase: Phase, location: Location) -> Diagnostic {
    Diagnostic::new(code(), severity, phase, location)
}

fn here(at: JsonPath) -> Location {
    Location::new(None, None, at, None)
}

/// Every field of two findings, `kept` and the detail included.
fn same(left: &Diagnostic, right: &Diagnostic) {
    assert_eq!(left, right);
    assert_eq!(left.kept, right.kept, "kept");
    assert_eq!(left.detail, right.detail, "detail");
}

/// A definition of the test's own: a closing line is a family's.
static CLOSING: CodeDef<0> = CodeDef::new("spawn/closing", Kind::Closing, Class::Error, "closing");

#[test]
fn the_closing_line_is_an_error_of_the_validate_phase_without_a_location() {
    same(
        &crate::load::closing(&CLOSING),
        &Diagnostic::new(
            Code::from(&CLOSING),
            Severity::Error,
            Phase::Validate,
            Location::default(),
        ),
    );
}

#[test]
fn the_load_error_is_an_error_of_the_parse_phase_without_a_location() {
    same(
        &crate::load::error(code()),
        &long(Severity::Error, Phase::Parse, Location::default()),
    );
}

#[test]
fn the_reader_finding_is_a_parse_finding_at_the_member() {
    for severity in [Severity::Info, Severity::Warning, Severity::Error] {
        let mut d = Diagnostics::default();
        crate::read::finding(code(), severity, &at(), &mut d);
        let told: Vec<_> = d.iter().cloned().collect();
        assert_eq!(told, [long(severity, Phase::Parse, here(at()))]);
    }
}
