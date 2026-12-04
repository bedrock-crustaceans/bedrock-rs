//! The extension point of a composition, as far as one file shows it: only a pack the game
//! ships may name one. Whether a root declares it is the stack's, in `bedrock_addon`.

use crate::common::*;

/// Only a pack the game ships may name an extension point.
#[test]
fn an_add_on_composition_with_an_extension_point_is_refused() {
    let text = composition_json("demo:c", r#""extension_point": "demo:slot""#, DIVIDER);
    let d = rejects(composition(&text));
    assert_eq!(
        found(&d),
        [
            error("ddui/extension_point_overridden", POINT_AT, OVERRIDEN),
            failed_to_load()
        ]
    );
    assert_eq!(spanned(&text, d.iter().next().unwrap()), r#""demo:slot""#);
}

/// The same member in a shipped pack is the stack's to check, not the file's.
#[test]
fn a_shipped_composition_with_an_extension_point_loads() {
    let shipped = composition_json("minecraft:c", r#""extension_point": "demo:slot""#, DIVIDER);
    let document = loads(composition_in(&shipped, &cx(E20, true)));
    assert_eq!(
        document.attribs.extension_point.as_deref(),
        Some("demo:slot")
    );
}

/// The namespace rule does not end the validation: both messages, in the client's order.
#[test]
fn the_namespace_rule_and_the_extension_point_rule_are_both_reported() {
    let text = composition_json("minecraft:c", r#""extension_point": "demo:slot""#, DIVIDER);
    assert_eq!(
        found(&rejects(composition(&text))),
        [
            error("ddui/external_namespace", COMPOSITION_ID, EXTERNAL),
            error("ddui/extension_point_overridden", POINT_AT, OVERRIDEN),
            failed_to_load()
        ]
    );
}
