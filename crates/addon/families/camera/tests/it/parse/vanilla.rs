//! The documents the game ships, read without a finding.
//!
//! The presets are copied unchanged from the BDS 1.26.36.1 `behavior_packs/vanilla/cameras/presets/`
//! and `behavior_packs/experimental_creator_cameras/cameras/presets/` (`vanilla/`), and from the
//! 1.26.60 packs (`vanilla_current/`). The camera entities are the seven documents of
//! `resource_packs/vanilla/cameras/` of the 1.26.20 development build (identical in retail
//! 1.26.45), `format_version` "1.26.10" (`vanilla_entities/`).

use std::collections::BTreeSet;

use crate::common::*;

#[test]
fn vanilla_presets_load_without_a_finding() {
    for name in VANILLA_PRESETS {
        let document = loads(preset(&fixture(&format!(
            "vanilla/cameras/presets/{name}.json"
        ))));
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
    }
}

#[test]
fn the_1_26_60_vanilla_presets_load_without_a_finding() {
    for name in VANILLA_PRESETS {
        let document = loads(preset(&fixture(&format!(
            "vanilla_current/cameras/presets/{name}.json"
        ))));
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
    }
}

#[test]
fn the_seven_vanilla_camera_entities_load_without_a_finding() {
    for name in VANILLA_ENTITIES {
        let document = loads(entity(&vanilla_entity(name)));
        assert!(
            document.diagnostics().is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        assert!(
            document.description.identifier.starts_with("minecraft:"),
            "{name}"
        );
    }
}

#[test]
fn the_vanilla_camera_entities_use_30_of_the_31_components() {
    // All but `minecraft:camera_fly_move`.
    let keys: BTreeSet<String> = VANILLA_ENTITIES
        .into_iter()
        .flat_map(|name| component_keys(&vanilla_entity(name)))
        .collect();
    assert_eq!(keys.len(), 30);
    assert!(!keys.contains("minecraft:camera_fly_move"));
}
