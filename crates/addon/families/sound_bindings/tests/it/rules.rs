//! The findings of a `sounds.json` read on its own.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_sound_bindings::SoundBindings;

/// A copy whose `copper_chest` names a base it cannot see, `loop` one that is itself, and
/// `known` one that the copy defines.
const BASES: &str = r#"{"block_sounds": {"copper_chest": {"base": "copper"}, "loop": {"base": "loop"},
    "known": {"base": "stone"}, "stone": {"events": {"hit": "hit.stone"}}}}"#;

fn bases() -> bedrock_addon_core::document::Document<SoundBindings> {
    SoundBindings::parse(
        &PackPath::new("sounds.json").unwrap(),
        BASES.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("the file loads")
}

/// A cycle is in the file itself; the unknown base may be a lower pack's, so a single copy
/// does not judge it.
#[test]
fn a_single_copy_reports_a_base_cycle_and_not_a_base_it_cannot_see() {
    let document = bases();
    let codes: Vec<&str> = document.diagnostics().iter().map(|d| d.code.id()).collect();
    assert_eq!(codes, ["sound_bindings/recursive_base"]);
}

#[test]
fn a_single_copy_inherits_from_a_base_it_defines_and_not_from_one_it_cannot_see() {
    let document = bases();
    assert_eq!(
        document.block_sound("known", "hit").unwrap().sound,
        "hit.stone"
    );
    assert!(document.block_sound("copper_chest", "hit").is_none());
}

/// The five bindings of vanilla 1.26.70's `sounds.json` that name level sound events 1.26.70
/// added, each at its own path.
const VANILLA_1_26_70: &str = r#"{"individual_event_sounds": {"events": {"convert_to_frostbite": {"sound": "mob.zombie.converted_to_frostbite"}, "record.flurry": {"sound": "record.flurry"}}}, "block_sounds": {"brittle_ice": {"events": {"crack": {"sound": "block.brittle_ice.crack"}}}}, "entity_sounds": {"entities": {"drowned": {"events": {"convert_to_zombie": {"sound": "mob.drowned.converted_to_zombie"}}}, "parrot": {"events": {"imitate.frostbite": {"sound": "mob.imitate.frostbite"}}}}}}"#;

#[test]
fn the_events_vanilla_1_26_70_binds_are_level_sound_events() {
    let document = SoundBindings::parse(
        &PackPath::new("sounds.json").unwrap(),
        VANILLA_1_26_70.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("the file loads");
    let unknown: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|d| d.code.id() == "sound_bindings/not_an_event")
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(unknown, [] as [&str; 0]);
}
