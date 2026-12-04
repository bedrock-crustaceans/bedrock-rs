//! Members and components the family does not know, in a legacy document: the legacy parser
//! reads past them and the game stores nothing of them. (From 1.20.80 they refuse the
//! document: `parse::refusals`.)

use crate::common::{
    COMPONENTS, LEGACY, UNKNOWN_AT_EVERY_LEVEL, component, effect, findings, json, loaded,
};

/// The legacy parser reads past an unknown member without a word: our own note, an
/// information, and the member is not kept.
#[test]
fn an_unknown_member_of_a_legacy_document_is_noted_and_not_kept() {
    let sphere = r#""minecraft:emitter_shape_sphere": {"radius": 1, "radious": 2}"#;
    let effect = loaded(&effect(LEGACY, sphere));
    assert_eq!(
        findings(effect.diagnostics()),
        [format!(
            "Info {COMPONENTS}/minecraft:emitter_shape_sphere/radious core/unrecognized_field: unrecognized field"
        )]
    );
    assert_eq!(
        component(&effect, "minecraft:emitter_shape_sphere"),
        json(r#"{"radius": 1}"#)
    );
}

/// An unknown member at every level of a legacy document is noted, and none is kept.
#[test]
fn an_unknown_member_at_every_level_of_a_legacy_document_is_noted() {
    let text =
        format!(r#"{{"format_version": "1.10.0", "particle_effect": {UNKNOWN_AT_EVERY_LEVEL}}}"#);
    let effect = loaded(&text);
    assert_eq!(
        findings(effect.diagnostics())
            .iter()
            .filter(|line| line.starts_with("Info") && line.contains("core/unrecognized_field"))
            .count(),
        7,
        "{:#?}",
        findings(effect.diagnostics())
    );
    assert!(effect.extra.is_empty());
}

/// The legacy parser reads past an unknown component with its line, which names the key; the
/// document loads.
#[test]
fn an_unknown_component_of_a_legacy_document_is_told_and_skipped() {
    let legacy = loaded(&effect(LEGACY, r#""x:y": {"a": 1}"#));
    assert_eq!(
        findings(legacy.diagnostics()),
        [
            "Error particle_effect/components/x:y particle/unrecognized_component: Unrecognized component name 'x:y' in particle effect"
        ]
    );
}

/// Below 1.20.80 the legacy parser reads the text itself: a third root member is noted.
#[test]
fn a_third_root_member_of_a_legacy_document_is_noted() {
    let text = effect(LEGACY, "");
    let legacy = loaded(&format!(r#"{{"x": 1, {}"#, &text[1..]));
    assert_eq!(
        findings(legacy.diagnostics()),
        ["Info x core/unrecognized_field: unrecognized field"]
    );
}

/// A 1.10.0 document with an unknown member and an unknown component loads with the legacy
/// lines and holds neither.
#[test]
fn a_legacy_document_with_an_unknown_member_and_component_is_told_of_both() {
    let text = crate::common::document(
        LEGACY,
        r#""zz": 1, "components": {"minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": 1, "c": 3}, "x:y": {"a": 1}}"#,
    );
    let document = loaded(&text);
    let codes: Vec<String> = findings(document.diagnostics());
    assert!(
        codes
            .iter()
            .any(|line| line.starts_with("Info particle_effect/zz core/unrecognized_field")),
        "{codes:?}"
    );
    assert!(
        codes.iter().any(|line| line
            .starts_with("Error particle_effect/components/x:y particle/unrecognized_component")),
        "{codes:?}"
    );
    assert!(document.extra.is_empty());
}
