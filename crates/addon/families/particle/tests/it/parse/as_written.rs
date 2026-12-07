//! `parse_as_written`: the struct the version selects, before any upgrade.

use bedrock_addon_core::document::JsonDocument as _;
use bedrock_addon_family_particle::ParticleEffect;
use bedrock_addon_family_particle::component::ParticleComponent;
use bedrock_addon_family_particle::history::{ParticleHistory, v1_10_0};

use crate::common::{context, documents_of_each_era, path};

/// `parse_as_written` gives the struct the version selects, as written: not upgraded, and a
/// legacy point emitter without the direction the upgrade gives it.
#[test]
fn parsing_as_written_gives_the_struct_the_version_selects() {
    let cx = context();
    for (version, legacy, text) in documents_of_each_era() {
        let written = ParticleEffect::parse_as_written(&path(), text.as_bytes(), &cx).unwrap();
        assert!(!written.version().upgraded);
        match written.value() {
            ParticleHistory::V1_10_0(effect) => {
                assert!(legacy, "{version}");
                assert_eq!(effect.format_version.to_string(), version);
                assert_eq!(effect.components.len(), 4);
                // As written: the point has no direction yet.
                let v1_10_0::Component::Typed(ParticleComponent::EmitterShapePoint(point)) =
                    &effect.components["minecraft:emitter_shape_point"]
                else {
                    panic!();
                };
                assert_eq!(point.direction, None);
            }
            ParticleHistory::V1_20_80(_) | ParticleHistory::V1_26_70(_) => {
                assert!(!legacy, "{version}");
            }
        }
    }
}
