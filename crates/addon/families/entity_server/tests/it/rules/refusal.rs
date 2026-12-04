//! The closing line of a refused entity: the game's production line, the phase that failed and
//! the first error.

use crate::common::{FAILED_TO_LOAD, VALIDATE_ERRORS, parse_findings};

/// An entity refused in validation closes with the validate
/// prefix, then the first error's member and text (`validatePreferredPathComponent`).
#[test]
fn an_entity_refused_in_validation_closes_with_the_validate_prefix() {
    let text = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "test:mob"}, "components": {"minecraft:preferred_path": {"preferred_path_blocks": [{"cost": 0, "blocks": ["minecraft:stone"]}, {"cost": 3, "blocks": ["minecraft:stone"]}]}}}}"#;
    let (told, texts, loaded) = parse_findings(text);
    assert!(!loaded, "{told:#?}");
    let last = texts.last().expect("an error");
    assert!(
        last.starts_with(&format!(
            "{FAILED_TO_LOAD}{VALIDATE_ERRORS}components/minecraft:preferred_path"
        )) && last.ends_with("Duplicate block descriptors in two costing groups minecraft:stone"),
        "{texts:#?}"
    );
}
