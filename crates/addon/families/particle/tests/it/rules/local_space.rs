//! The emitter's local space: rotation needs position, and velocity counts only alone.

use bedrock_addon_family_particle::component::EmitterLocalSpace;

use crate::common::{CEREAL, LEGACY, assert_has, effect, findings, loaded};

const SPACE: &str = "particle_effect/components/minecraft:emitter_local_space";

/// Rotation without position is not supported: the game's line, and both are held false, in
/// both eras.
#[test]
fn rotation_without_position_is_told_and_held_false() {
    for version in [LEGACY, CEREAL] {
        let rotated = loaded(&effect(
            version,
            r#""minecraft:emitter_local_space": {"position": false, "rotation": true, "velocity": true}"#,
        ));
        assert_has(
            rotated.diagnostics(),
            &format!(
                "Error {SPACE}/rotation particle/rotation_without_position: We do not support rotation being true and position being false"
            ),
        );
        let stored = rotated.components.get::<EmitterLocalSpace>().unwrap();
        assert_eq!(
            (stored.position, stored.rotation, stored.velocity),
            (Some(false), Some(false), Some(false)),
            "{version}"
        );
    }
}

/// Velocity counts only when position and rotation are false: beside position it is held
/// false, which we note with an information, in both eras.
#[test]
fn velocity_beside_position_is_noted_and_held_false() {
    for version in [LEGACY, CEREAL] {
        let positioned = loaded(&effect(
            version,
            r#""minecraft:emitter_local_space": {"position": true, "velocity": true}"#,
        ));
        assert_eq!(
            findings(positioned.diagnostics()),
            [format!(
                "Info {SPACE}/velocity core/invalid_value: invalid value"
            )],
            "{version}"
        );
        let stored = positioned.components.get::<EmitterLocalSpace>().unwrap();
        assert_eq!(
            (stored.position, stored.rotation, stored.velocity),
            (Some(true), None, Some(false)),
            "{version}"
        );
    }
}

#[test]
fn velocity_alone_is_kept() {
    for version in [LEGACY, CEREAL] {
        let free = loaded(&effect(
            version,
            r#""minecraft:emitter_local_space": {"position": false, "rotation": false, "velocity": true}"#,
        ));
        assert_eq!(findings(free.diagnostics()), [] as [&str; 0], "{version}");
        let stored = free.components.get::<EmitterLocalSpace>().unwrap();
        assert_eq!(stored.velocity, Some(true), "{version}");
    }
}
