//! Vanilla's own file in the stack: the world gate on a base-game pack's file, and the current
//! file alone.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Content;
use bedrock_addon::families::biome_client_legacy::BiomesClientLegacy;
use bedrock_addon::pack::{PackOrigin, PackStack, Resource};
use bedrock_addon::version::{BaseGameVersion, SemVersion};

use super::super::common::{
    FILE, context, fixture, found, json, legacy, pack, path, rgba, stack_in, user,
};

/// From world 1.21.40, and for `*`, a base-game pack's file takes no part.
#[test]
fn from_world_1_21_40_a_base_game_pack_s_file_takes_no_part() {
    let packs = || {
        vec![
            user(1, "mine", r#"{"biomes": {"a:mine": {}}}"#),
            pack(
                2,
                "vanilla",
                PackOrigin::Package,
                vec![(FILE, r#"{"biomes": {"a:vanilla": {}}}"#.to_owned())],
            ),
        ]
    };
    let at = |world: BaseGameVersion| {
        let stack = stack_in(packs(), world);
        let keys: Vec<String> = legacy(&stack)
            .biomes
            .keys()
            .map(|id| id.as_str().to_owned())
            .collect();
        let skipped = found(&stack, |c| {
            matches!(c.id(), "core/vanilla_biome_client_legacy_skipped")
        });
        (keys, skipped)
    };
    let version = |a, b, c| BaseGameVersion::new(SemVersion::new(a, b, c));
    for world in [
        version(1, 21, 30),
        version(1, 21, 39),
        BaseGameVersion::INCOMPATIBLE,
    ] {
        let (keys, skipped) = at(world);
        assert_eq!(keys, ["a:vanilla", "a:mine"]);
        assert!(skipped.is_empty());
    }
    for world in [
        version(1, 21, 40),
        version(1, 26, 0),
        BaseGameVersion::ANY,
        // No world version: we treat it as the engine's.
        BaseGameVersion::EMPTY,
    ] {
        let (keys, skipped) = at(world);
        assert_eq!(keys, ["a:mine"]);
        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].severity, Severity::Info);
        assert_eq!(skipped[0].location.pack.as_ref().unwrap().name(), "vanilla");
        assert_eq!(skipped[0].location.path.as_ref().unwrap().as_str(), FILE);
    }
}

/// A user pack's file is read whatever the world.
#[test]
fn a_user_pack_s_file_is_read_whatever_the_world() {
    let stack = stack_in(
        vec![user(1, "mine", r#"{"biomes": {"a:mine": {}}}"#)],
        BaseGameVersion::new(SemVersion::new(1, 26, 0)),
    );
    assert_eq!(legacy(&stack).biomes.len(), 1);
}

/// Vanilla's current file, in a base-game pack of a world below 1.21.40.
fn vanilla_alone() -> PackStack<Resource> {
    let vanilla = pack(
        1,
        "vanilla",
        PackOrigin::Package,
        vec![(FILE, fixture("vanilla/biomes_client.json"))],
    );
    stack_in(
        vec![vanilla],
        BaseGameVersion::new(SemVersion::new(1, 21, 30)),
    )
}

/// Vanilla's current file alone gives water colours and no
/// per-biome fog.
#[test]
fn vanilla_s_file_alone_gives_water_colours_and_no_fog() {
    let stack = vanilla_alone();
    let value = legacy(&stack);
    assert!(value.biomes.len() > 60, "{}", value.biomes.len());
    assert!(
        value
            .biomes
            .values()
            .all(|entry| entry.fog_ids_to_merge.is_empty())
    );
    assert!(value.biomes.values().all(|entry| entry.old_fog.is_none()));
    assert!(
        value
            .biomes
            .values()
            .all(|entry| entry.water_surface_color.is_some())
    );
    let default = value.default.as_ref().expect("a default entry");
    assert_eq!(default.water_surface_color, Some(rgba(0x44, 0xAF, 0xF5)));
    assert_eq!(default.water_surface_transparency, Some(0.65));
    assert!(value.diagnostics().all(|d| d.severity < Severity::Warning));
}

/// The file on its own, outside a stack, reads as the stack merges it and writes its merged
/// JSON.
#[test]
fn vanilla_s_file_on_its_own_reads_as_the_stack_merges_it() {
    let stack = vanilla_alone();
    let value = legacy(&stack);
    let text = fixture("vanilla/biomes_client.json");
    let alone = BiomesClientLegacy::parse(&path(), text.as_bytes(), &context()).unwrap();
    assert_eq!(alone.value(), value.value());
    assert_eq!(json(&alone.to_json().unwrap()), value.merged);
}
