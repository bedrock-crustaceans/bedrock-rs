//! Writing a simplified document back.

use crate::common::{REGISTERED, engine, experiment, loads, modern, round_trip};

#[test]
fn the_engine_s_simplified_documents_round_trip() {
    for name in ["case-5.json", "case-6.json", "case-8.json", "case-9.json"] {
        let document = loads(&engine(name), &experiment());
        round_trip(document.value(), "spawn_rules/x.json", &experiment());
    }
}

#[test]
fn a_placement_of_registered_names_round_trips() {
    let document = loads(&modern("1.21.60", REGISTERED), &experiment());
    round_trip(document.value(), "spawn_rules/x.json", &experiment());
}

#[test]
fn a_document_is_written_without_inventing_members() {
    let document = loads(
        &modern("1.21.60", r#", "conditions": [{"weight": 99}]"#),
        &experiment(),
    );
    let text = round_trip(document.value(), "spawn_rules/x.json", &experiment());
    assert!(
        !text.contains("herds") && !text.contains("placement"),
        "{text}"
    );
}

#[test]
fn a_document_with_several_conditions_round_trips() {
    let text = modern(
        "1.21.60",
        r#", "conditions": [{"weight": 99}, {"weight": 1, "herds": [{"min": 1}, {"max": 6}, {"min": 2, "max": 6, "event": "minecraft:make_white"}], "mob_event_filter": "mob:filter", "biome_filter": {"test": "has_biome_tag", "operator": "==", "value": "plains"}}]"#,
    );
    let document = loads(&text, &experiment());
    round_trip(document.value(), "spawn_rules/x.json", &experiment());
}
