//! The namespace rule on a collection name: what the game's `NamespaceConstraint` refuses, a
//! user pack and a base-game pack differing in the `minecraft` namespace.

use super::common::*;

fn seasons(collection: &str) -> String {
    file(&entry(collection, &["a", "b"]))
}

const AT: &str = "minecraft:shifts/collections/0/collection";

/// The game's `NonBaseGamePackMinecraftNamespace`.
#[test]
fn a_user_pack_may_not_declare_a_minecraft_collection() {
    let diagnostics = rejected(&seasons("minecraft:seasons"));
    let finding = one_error(&diagnostics, "shifts/invalid_namespace");
    assert_eq!(finding.location.json_path.to_string(), AT);
}

/// The game's `BaseGamePackMinecraftNamespace`.
#[test]
fn a_base_game_pack_may_declare_a_minecraft_collection() {
    let document = parse_with(&seasons("minecraft:seasons"), &context(true))
        .unwrap_or_else(|rejected| panic!("{:#?}", lines(&rejected.diagnostics)));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn the_minecraft_namespace_is_refused_in_any_case() {
    for name in ["Minecraft:seasons", "MINECRAFT:seasons"] {
        one_error(&rejected(&seasons(name)), "shifts/invalid_namespace");
    }
}

#[test]
fn a_collection_needs_a_namespace_in_either_pack() {
    for name in ["seasons", "minecraft:", ":seasons", ""] {
        for base_game in [false, true] {
            let refused = parse_with(&seasons(name), &context(base_game)).unwrap_err();
            let finding = one_error(&refused.diagnostics, "shifts/needs_namespace");
            assert_eq!(finding.location.json_path.to_string(), AT, "{name:?}");
        }
    }
}

/// A longer namespace that only starts like `minecraft`, and a second colon, pass.
#[test]
fn a_namespace_that_only_starts_like_minecraft_passes() {
    for name in ["minecrafty:seasons", "xminecraft:seasons", "demo:a:b"] {
        assert!(loads(&seasons(name)).diagnostics().is_empty(), "{name}");
    }
}

/// The namespace of a later entry is found at its own index.
#[test]
fn a_refused_entry_names_its_index() {
    let text = file(&format!(
        "{}, {}",
        entry("a:b", &[]),
        entry("noprefix", &[])
    ));
    let diagnostics = rejected(&text);
    let finding = one_error(&diagnostics, "shifts/needs_namespace");
    assert_eq!(
        finding.location.json_path.to_string(),
        "minecraft:shifts/collections/1/collection"
    );
}
