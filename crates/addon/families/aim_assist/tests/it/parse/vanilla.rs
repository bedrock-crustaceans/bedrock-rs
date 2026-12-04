//! The game's own files, read without a finding.

use crate::common::*;

#[test]
fn vanillas_preset_loads_without_a_finding() {
    // Copied unchanged from the BDS 1.26.36.1 `behavior_packs/vanilla/aim_assist/`.
    let document = loads(preset(&fixture("vanilla/presets/aim_assist_preset.json")));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.identifier.as_str(), "minecraft:aim_assist_default");
    assert_eq!(document.liquid_targeting_list.as_ref().unwrap().len(), 19);
}

#[test]
fn vanillas_categories_load_without_a_finding() {
    let document = loads(categories(&fixture("vanilla/categories/categories.json")));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn the_1_26_60_vanilla_preset_is_the_one_of_1_26_36() {
    // The 1.26.60 files (`vanilla_unpacked/behavior_packs/vanilla/aim_assist/`, copied verbatim)
    // read as the BDS 1.26.36.1 ones.
    let current = loads(preset(&fixture(
        "vanilla_current/presets/aim_assist_preset.json",
    )));
    let older = loads(preset(&fixture("vanilla/presets/aim_assist_preset.json")));
    assert_eq!(current.value(), older.value());
}

#[test]
fn the_1_26_60_vanilla_categories_are_the_ones_of_1_26_36() {
    let current = loads(categories(&fixture(
        "vanilla_current/categories/categories.json",
    )));
    let older = loads(categories(&fixture("vanilla/categories/categories.json")));
    assert_eq!(current.value(), older.value());
}

#[test]
fn the_presets_of_the_engines_command_tests_load_without_a_finding() {
    // The two preset literals of `AimAssistCommandServerTests` (`PRESET_JSON_1`,
    // `VANILLA_PRESET_JSON_1`), as the command tests need them registered.
    for (file, identifier) in [
        ("preset.json", "test:preset1"),
        ("vanilla_preset.json", "minecraft:preset1"),
    ] {
        let document = loads(preset(&fixture(&format!("engine/{file}"))));
        assert!(
            document.diagnostics().is_empty(),
            "{file}: {:#?}",
            document.diagnostics()
        );
        assert_eq!(document.identifier.as_str(), identifier);
        assert!(!document.version().upgraded, "{file}: read at 1.21.120");
    }
}
