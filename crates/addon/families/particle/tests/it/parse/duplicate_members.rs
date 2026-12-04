//! A member written twice.

use bedrock_addon_family_particle::component::{EmitterRateInstant, EmitterShapeSphere};

use crate::common::{BASE, CEREAL, DESCRIPTION, LEGACY, findings, loaded, number};

/// A member written twice keeps its last value, whole, before anything reads the document:
/// the identifier, a component, a member of one. (The version is read otherwise:
/// `versions::the_first_of_two_format_versions_is_the_one_read`.)
#[test]
fn a_member_written_twice_keeps_its_last_value() {
    for version in [LEGACY, CEREAL] {
        let text = format!(
            r#"{{"format_version": "{version}", "particle_effect": {{"description": {{"identifier": "demo:first"}}, {DESCRIPTION}, "components": {{{BASE}, "minecraft:emitter_rate_instant": {{"num_particles": 2, "num_particles": 3}}, "minecraft:emitter_shape_sphere": {{"radius": [1]}}, "minecraft:emitter_shape_sphere": {{"radius": 4}}}}}}}}"#
        );
        let effect = loaded(&text);
        assert_eq!(findings(effect.diagnostics()), [] as [&str; 0], "{version}");
        assert_eq!(effect.description.identifier.as_str(), "demo:spark");
        let rate = effect.components.get::<EmitterRateInstant>().unwrap();
        assert_eq!(rate.num_particles, number(3.0), "{version}");
        let sphere = effect.components.get::<EmitterShapeSphere>().unwrap();
        assert_eq!(sphere.radius, Some(number(4.0)), "{version}");
    }
}
