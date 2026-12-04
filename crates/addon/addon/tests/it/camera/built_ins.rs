//! The presets the stack's camera group treats as the game's own.

use bedrock_addon::diagnostic::Severity;

use super::common::*;
use super::stacks::{stack, stack_with};

#[test]
fn a_list_naming_a_vanilla_preset_loads_without_the_vanilla_pack_but_not_an_unknown_one() {
    let file = |name: &'static str, cameras: &str| (name, list_json("1.21.60", "ex:l", cameras));
    let loaded = stack(&[&[file(
        "cameras/lists/l.json",
        r#"["minecraft:first_person", "minecraft:control_scheme_camera", "minecraft:free"]"#,
    )]]);
    assert_eq!(loaded.cameras().lists.len(), 1);
    assert!(group(loaded.cameras(), Severity::Error).is_empty());
    let loaded = stack(&[&[file(
        "cameras/lists/l.json",
        r#"["minecraft:death_camera"]"#,
    )]]);
    assert!(loaded.cameras().lists.is_empty());
}

/// A host's provider answers for the game's presets instead of the tables, as in the link pass:
/// a preset it does not know is unknown, vanilla's or not.
#[test]
fn a_hosts_provider_replaces_the_vanilla_preset_names() {
    struct Host;
    impl bedrock_addon::load::BuiltIns for Host {
        fn contains(&self, kind: &'static str, id: &str) -> bool {
            (kind, id) == ("camera preset", "host:cam")
        }
    }
    let with_host = |cameras: &str| {
        let options = bedrock_addon::load::LoadOptions {
            built_ins: Some(std::sync::Arc::new(Host)),
            ..bedrock_addon::load::LoadOptions::default()
        };
        let file = (
            "cameras/lists/l.json",
            list_json("1.21.60", "ex:l", cameras),
        );
        stack_with(&[&[file]], options)
    };
    assert_eq!(with_host(r#"["host:cam"]"#).cameras().lists.len(), 1);
    assert!(
        with_host(r#"["minecraft:first_person"]"#)
            .cameras()
            .lists
            .is_empty(),
        "the host does not know minecraft:first_person"
    );
}
