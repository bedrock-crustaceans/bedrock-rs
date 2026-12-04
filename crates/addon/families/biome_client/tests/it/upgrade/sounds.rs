//! The ambient sounds of the step from 1.21.110: the 1.21.120 shape of `addition`, and the
//! underwater sounds, copied from a custom biome's own and the game's for a vanilla biome.

use bedrock_addon_family_biome_client::component::AmbientSounds;

use crate::common::{biome, component, context, json, loads, synthesized};

/// A custom biome's sounds are copied to the underwater members; the members the game writes
/// as `""` stay absent and read `""`.
#[test]
fn a_custom_biome_s_sounds_are_copied_under_water() {
    let loaded = loads(
        &biome(
            "1.21.110",
            "myns:glade",
            r#""minecraft:ambient_sounds": {"addition": "ambient.cave", "loop": "ambient.glade.loop"}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:ambient_sounds"),
        Some(json(
            r#"{"addition": {"asset": "ambient.cave", "chance": 0.0111}, "loop": "ambient.glade.loop",
                "underwater_addition": {"asset": "ambient.cave", "chance": 0.0111},
                "underwater_loop": "ambient.glade.loop"}"#
        ))
    );
    let sounds = loaded.components.get::<AmbientSounds>().unwrap();
    assert_eq!(sounds.mood(), "");
    assert_eq!(sounds.underwater_mood(), "");
    assert_eq!(sounds.loop_sound(), "ambient.glade.loop");
}

#[test]
fn a_custom_biome_s_mood_is_copied_under_water() {
    let mood = loads(
        &biome(
            "1.21.110",
            "myns:glade",
            r#""minecraft:ambient_sounds": {"mood": "ambient.m"}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&mood, "minecraft:ambient_sounds"),
        Some(json(
            r#"{"mood": "ambient.m", "underwater_mood": "ambient.m"}"#
        ))
    );
}

#[test]
fn a_custom_biome_without_ambient_sounds_gets_none() {
    let none = loads(&biome("1.21.110", "myns:glade", ""), &context());
    assert_eq!(component(&none, "minecraft:ambient_sounds"), None);
}

/// A vanilla biome's own sounds are kept, and its underwater sounds are the game's.
#[test]
fn a_vanilla_biome_s_underwater_sounds_are_the_game_s() {
    let loaded = loads(
        &biome(
            "1.21.110",
            "minecraft:river",
            r#""minecraft:ambient_sounds": {"addition": "x", "loop": "y"}"#,
        ),
        &context(),
    );
    assert_eq!(
        component(&loaded, "minecraft:ambient_sounds"),
        Some(json(
            r#"{"addition": {"asset": "x", "chance": 0.0111}, "loop": "y",
                "underwater_addition": {"asset": "ambient.underwater.additions", "chance": 0.01},
                "underwater_loop": "ambient.underwater.loop"}"#
        ))
    );
    assert_eq!(
        loaded
            .components
            .get::<AmbientSounds>()
            .unwrap()
            .underwater_mood(),
        ""
    );
}

/// A vanilla biome without the component gets one with the underwater ambience only.
#[test]
fn a_vanilla_biome_without_ambient_sounds_gets_the_underwater_ambience() {
    let inserted = loads(&biome("1.21.110", "minecraft:river", ""), &context());
    assert_eq!(
        component(&inserted, "minecraft:ambient_sounds"),
        Some(json(
            r#"{"underwater_addition": {"asset": "ambient.underwater.additions", "chance": 0.01},
                "underwater_loop": "ambient.underwater.loop"}"#
        ))
    );
    assert!(synthesized(&inserted).contains(&"minecraft:ambient_sounds"));
}

/// An `addition` the older document wrote empty stays absent. The game keeps chance 0.0111
/// beside the empty name, which has no 1.21.120 JSON.
#[test]
fn an_empty_addition_stays_absent() {
    let loaded = loads(&crate::common::empty_addition(), &context());
    assert_eq!(
        component(&loaded, "minecraft:ambient_sounds"),
        Some(json(r#"{"loop": "l", "underwater_loop": "l"}"#))
    );
}

/// A 1.21.100 `demo:marsh` whose ambient sounds are `sounds`: what its load says
/// (`code Severity at path`, the Molang note and the components a step inserts aside), and the
/// text it is written as, on one line. The written text has to load.
#[track_caller]
fn marsh_with_sounds(sounds: &str) -> (Vec<String>, String) {
    let text = biome(
        "1.21.100",
        "demo:marsh",
        &format!(r#""minecraft:ambient_sounds": {{{sounds}}}"#),
    );
    let document = loads(&text, &context());
    let told = document
        .diagnostics()
        .iter()
        .filter(|f| {
            !matches!(
                f.code.id(),
                "core/molang_not_checked" | "core/synthesized_component"
            )
        })
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    let written = document.to_json().expect("written");
    loads(&written, &context());
    (
        told,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// An `addition` that is the empty text names no sound; the 1.21.120 shape has no place for it
/// and it goes: noted at the member.
#[test]
fn an_empty_ambient_addition_the_step_leaves_out_is_noted_at_the_member() {
    let (found, written) = marsh_with_sounds(r#""addition":"","loop":"ambient.cave""#);
    assert_eq!(
        found,
        [
            "core/dropped_field Info at minecraft:client_biome/components/minecraft:ambient_sounds/addition"
        ]
    );
    assert!(!written.contains("addition"), "{written}");
    let (found, _) = marsh_with_sounds(r#""loop":"ambient.cave""#);
    assert_eq!(found, [] as [&str; 0]);
}
