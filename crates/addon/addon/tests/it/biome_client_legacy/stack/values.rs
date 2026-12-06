//! The values of a merged entry: the transparency's clamp, and members of the wrong type, which
//! the game ignores.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::{PackStack, Resource};

use super::super::common::{found, legacy, merged, plains};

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
