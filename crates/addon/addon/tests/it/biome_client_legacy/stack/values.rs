//! The values of a merged entry: the transparency's clamp, and members of the wrong type, which
//! the game ignores.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::{PackStack, Resource};

use super::super::common::{found, ids, legacy, merged, plains};

/// The plains entry with `water_surface_transparency` written `value`.
fn transparency(value: &str) -> PackStack<Resource> {
    merged(&[&format!(
        r#"{{"biomes": {{"minecraft:plains": {{"water_surface_transparency": {value}}}}}}}"#
    )])
}

/// Clamped to `[0, 1]`, with an info.
#[test]
fn the_transparency_is_clamped_to_0_and_1_with_an_info() {
    for (value, clamped) in [("1.7", 1.0), ("-0.5", 0.0)] {
        let stack = transparency(value);
        assert_eq!(plains(&stack).water_surface_transparency, Some(clamped));
        let warned = found(&stack, |c| matches!(c.id(), "core/clamped_value"));
        assert_eq!(warned.len(), 1);
        assert_eq!(warned[0].severity, Severity::Info);
        assert_eq!(
            warned[0].location.json_path.to_string(),
            "biomes/minecraft:plains/water_surface_transparency"
        );
    }
}

#[test]
fn a_transparency_within_0_and_1_is_kept_silently() {
    for (value, kept) in [("0", 0.0), ("1", 1.0), ("0.65", 0.65)] {
        let stack = transparency(value);
        assert_eq!(plains(&stack).water_surface_transparency, Some(kept));
        assert_eq!(legacy(&stack).diagnostics().count(), 0);
    }
}

#[test]
fn a_transparency_that_is_no_number_is_ignored_with_an_info() {
    let text = transparency(r#""x""#);
    assert_eq!(plains(&text).water_surface_transparency, None);
    let wrong = found(&text, |c| matches!(c.id(), "core/invalid_type"));
    assert_eq!(wrong.len(), 1);
    assert_eq!(wrong[0].severity, Severity::Info);
}

/// The other members of the wrong type are ignored the same way.
#[test]
fn the_other_members_of_the_wrong_type_are_ignored() {
    let others = merged(&[
        r#"{"biomes": {"minecraft:plains": {"water_surface_color": "blue", "fog_ids_to_merge": ["a:f", 3], "make_back_compat_fog": "yes", "water_fog_distance": "far"}}}"#,
    ]);
    assert_eq!(plains(&others).water_surface_color, None);
    assert_eq!(ids(plains(&others)), ["a:f"]);
    assert!(plains(&others).old_fog.is_none());
    assert_eq!(
        found(&others, |c| matches!(c.id(), "core/invalid_type")).len(),
        4
    );
}
