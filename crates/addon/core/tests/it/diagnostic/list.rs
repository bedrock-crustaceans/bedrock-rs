//! `Diagnostics`, the list of findings: its order, the questions it answers (errors, the most
//! severe finding, the first error past the kept ones), its summary, and putting its findings in
//! the file of an origin.

use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Severity, codes};
use bedrock_addon_core::document::Origin;
use bedrock_addon_core::pack_identity::{PackPath, PackRef, PackSide};
use bedrock_addon_json::JsonPath;

use super::common::{finding, mixed_findings};

#[test]
fn a_list_keeps_its_findings_in_the_order_pushed() {
    let diagnostics = mixed_findings();
    assert_eq!(diagnostics.len(), 4);
    assert!(!diagnostics.is_empty());
    let codes: Vec<_> = diagnostics.iter().map(|d| d.code.id()).collect();
    assert_eq!(
        codes,
        [
            "core/unknown_sound",
            "core/invalid_value",
            "core/no_splashes",
            "core/missing_required_field"
        ]
    );
    let by_ref: Vec<_> = (&diagnostics).into_iter().map(|d| d.severity).collect();
    let owned: Vec<_> = diagnostics.into_iter().map(|d| d.severity).collect();
    assert_eq!(by_ref, owned);
}

#[test]
fn an_empty_list_has_no_errors_and_no_severity() {
    let diagnostics = Diagnostics::default();
    assert!(diagnostics.is_empty());
    assert_eq!(diagnostics.len(), 0);
    assert!(!diagnostics.has_errors());
    assert_eq!(diagnostics.max_severity(), None);
    assert_eq!(diagnostics.first_error(), None);
    assert_eq!(diagnostics.at_least(Severity::Debug).count(), 0);
}

#[test]
fn has_errors_needs_an_error_level_finding() {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(finding(
        Code::from(&codes::UNKNOWN_SOUND),
        Severity::Warning,
    ));
    assert!(!diagnostics.has_errors());
    assert!(mixed_findings().has_errors());
}

#[test]
fn max_severity_is_the_most_severe() {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(finding(Code::from(&codes::NO_SPLASHES), Severity::Info));
    diagnostics.push(finding(
        Code::from(&codes::UNKNOWN_SOUND),
        Severity::Warning,
    ));
    diagnostics.push(finding(
        Code::from(&codes::LITERAL_IGNORED),
        Severity::Debug,
    ));
    assert_eq!(diagnostics.max_severity(), Some(Severity::Warning));
    assert_eq!(mixed_findings().max_severity(), Some(Severity::Error));
}

#[test]
fn at_least_filters_by_severity_in_order() {
    let diagnostics = mixed_findings();
    let warnings_up: Vec<_> = diagnostics
        .at_least(Severity::Warning)
        .map(|d| d.code.id())
        .collect();
    assert_eq!(
        warnings_up,
        [
            "core/unknown_sound",
            "core/invalid_value",
            "core/missing_required_field"
        ]
    );
    assert_eq!(diagnostics.at_least(Severity::Error).count(), 2);
    assert_eq!(diagnostics.at_least(Severity::Debug).count(), 4);
}

#[test]
fn first_error_is_the_earliest_error() {
    let diagnostics = mixed_findings();
    let first = diagnostics.first_error().expect("two errors");
    assert!(first.is(&codes::INVALID_VALUE));
}

#[test]
fn extend_appends_in_the_order_given() {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(finding(
        Code::from(&codes::UNKNOWN_SOUND),
        Severity::Warning,
    ));
    diagnostics.extend(mixed_findings());
    assert_eq!(diagnostics.len(), 5);
    assert_eq!(
        diagnostics.iter().nth(1).map(|d| &d.code),
        Some(&Code::from(&codes::UNKNOWN_SOUND))
    );
}

/// A kept error then a rejecting one: the game keeps the document after the first, so the
/// error that decides about the document is the second.
fn kept_then_rejecting() -> Diagnostics {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push_kept_error(finding(Code::from(&codes::INVALID_VALUE), Severity::Error));
    diagnostics.push(finding(
        Code::from(&codes::MISSING_REQUIRED_FIELD),
        Severity::Error,
    ));
    diagnostics
}

#[test]
fn first_error_skips_a_kept_error() {
    let diagnostics = kept_then_rejecting();
    let first = diagnostics.first_error().expect("a rejecting error");
    assert!(first.rejects(), "the first error is the first that rejects");
    assert!(first.is(&codes::MISSING_REQUIRED_FIELD));
}

#[test]
fn the_summary_names_a_rejecting_error_before_a_kept_one() {
    let diagnostics = kept_then_rejecting();
    let rejecting = diagnostics
        .iter()
        .find(|d| d.rejects())
        .expect("a rejecting error")
        .to_string();
    assert_eq!(diagnostics.summary().to_string(), rejecting);
}

#[test]
fn the_summary_of_only_kept_errors_names_the_first_of_them() {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(finding(
        Code::from(&codes::UNKNOWN_SOUND),
        Severity::Warning,
    ));
    diagnostics.push_kept_error(finding(Code::from(&codes::INVALID_VALUE), Severity::Error));
    let kept = diagnostics
        .iter()
        .nth(1)
        .expect("the kept error")
        .to_string();
    assert_eq!(diagnostics.summary().to_string(), kept);
}

#[test]
fn first_error_of_only_kept_errors_is_none() {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push_kept_error(finding(Code::from(&codes::INVALID_VALUE), Severity::Error));
    assert!(!diagnostics.has_errors());
    assert!(diagnostics.first_error().is_none());
    // The kept error stays visible at its severity.
    assert_eq!(diagnostics.at_least(Severity::Error).count(), 1);
}

#[test]
fn the_summary_of_no_findings_says_so() {
    assert_eq!(Diagnostics::default().summary().to_string(), "no findings");
}

#[test]
fn the_summary_names_the_first_error() {
    let diagnostics = mixed_findings();
    let first = diagnostics.first_error().expect("two errors").to_string();
    assert_eq!(diagnostics.summary().to_string(), first);
}

#[test]
fn the_summary_without_errors_names_the_most_severe_finding() {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(finding(Code::from(&codes::NO_SPLASHES), Severity::Info));
    diagnostics.push(finding(
        Code::from(&codes::UNKNOWN_SOUND),
        Severity::Warning,
    ));
    diagnostics.push(finding(
        Code::from(&codes::PERSONA_PIECE_PACK),
        Severity::Warning,
    ));
    let warning = finding(Code::from(&codes::UNKNOWN_SOUND), Severity::Warning).to_string();
    assert_eq!(diagnostics.summary().to_string(), warning);
}

/// The file a located list is put in.
fn fog_origin() -> Origin {
    Origin::file(
        PackRef::app_data(),
        PackSide::Resource,
        PackPath::from_static("fogs/a.json"),
    )
}

/// Two findings named where the file has them, after an upgrade moved `old` to `new`: the
/// list knows that the member the document holds at `new` is at `old` in the file.
fn moved_findings() -> (Diagnostics, JsonPath, JsonPath) {
    let (from, to) = (JsonPath::of_keys(["old"]), JsonPath::of_keys(["new"]));
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(finding(
        Code::from(&codes::UNKNOWN_SOUND),
        Severity::Warning,
    ));
    diagnostics.moved(from.clone(), to.clone());
    diagnostics.push(Diagnostic::error(Code::from(&codes::INVALID_VALUE)).at(to.clone()));
    diagnostics.name_as_the_file_has_it();
    assert_eq!(diagnostics.place_of(&to), from);
    (diagnostics, from, to)
}

#[test]
fn locate_puts_every_finding_in_the_file_of_the_origin() {
    let (mut diagnostics, from, _) = moved_findings();
    let origin = fog_origin();
    diagnostics.locate(&origin);
    assert_eq!(diagnostics.len(), 2);
    for found in &diagnostics {
        assert_eq!(found.location.pack, Some(origin.pack.clone()));
        assert_eq!(found.location.path, Some(origin.path.clone()));
    }
    assert_eq!(diagnostics.iter().nth(1).unwrap().location.json_path, from);
    assert_eq!(diagnostics.clone().located(&origin), diagnostics);
}

/// In place, the list keeps the places of the moves it has undone; the families'
/// take-and-repush copy (`std::mem::take`, then a push of each finding) drops them, and the
/// link pass then sees the member where the document holds it.
#[test]
fn locate_in_place_keeps_the_places_and_take_and_repush_drops_them() {
    let origin = fog_origin();
    let (mut in_place, from, to) = moved_findings();
    in_place.locate(&origin);
    assert_eq!(in_place.place_of(&to), from);
    assert_eq!(moved_findings().0.located(&origin).place_of(&to), from);

    let (mut repushed, _, _) = moved_findings();
    let found = std::mem::take(&mut repushed);
    for mut f in found {
        f.location.pack = Some(origin.pack.clone());
        f.location.path = Some(origin.path.clone());
        repushed.push(f);
    }
    assert_eq!(repushed, in_place, "the findings are the same either way");
    assert_eq!(repushed.place_of(&to), to, "the places are gone");
}
