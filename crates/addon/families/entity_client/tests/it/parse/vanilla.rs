//! The game's own client entity files read: they load without a warning, as what they are.

use bedrock_addon_core::version::FormatVersion;

use crate::common::*;

/// `experimental_y_2026_drop_4/entity/frostbite.entity.json` of 1.26.60 (client entity
/// 1.26.0).
#[test]
fn the_drop_4_frostbite_loads_without_a_warning_as_written_at_1_26_0() {
    let text = fixture("vanilla_frostbite.entity.json");
    let document = loaded(entity(&text, &rp(1, 26, 30)));
    clean(document.diagnostics());
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 0))
    );
}

#[test]
fn the_vanilla_sulfur_cube_loads_without_a_warning_with_its_hide_held_items() {
    let text = fixture("vanilla_sulfur_cube.entity.json");
    let document = loaded(entity(&text, &rp(1, 26, 30)));
    clean(document.diagnostics());
    assert!(
        document
            .description
            .slots
            .scripts
            .as_ref()
            .unwrap()
            .hide_held_items
            .is_some()
    );
}
