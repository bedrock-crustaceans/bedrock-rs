//! The sounds an item names (`src/pack/link/content/item_sound.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::item::*;
use super::common::{one, said, said_of, text};
use crate::link::common::hosted;

const KINDS: [&str; 1] = ["sound event"];
const DEFINITIONS: (&str, &str) = (
    "sounds/sound_definitions.json",
    r#"{"format_version": "1.20.20", "sound_definitions": {"demo.ping": {"sounds": ["sounds/demo/ping"]}}}"#,
);

/// A document of `version` whose sound members name `sound`: the six of the beta struct,
/// or at a stable version the five that take a sound name from 1.26.50 (the stable
/// `record.sound_event` is a level sound event, refused at the parse otherwise).
fn sounding(version: &str, sound: &str) -> String {
    let record = if version == "beta" {
        format!(r#""minecraft:record": {{"sound_event": "{sound}", "duration": 5.0}},"#)
    } else {
        String::new()
    };
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:wand"}}, "components": {{
        "minecraft:use_modifiers": {{"use_duration": 1.0, "start_sound": "{sound}"}},
        "minecraft:swing_sounds": {{"attack_miss": "{sound}", "attack_hit": "{sound}", "attack_critical_hit": "{sound}"}},
        {record}
        "minecraft:durability": {{"max_durability": 10}},
        "minecraft:durability_sensor": {{"durability_thresholds": [{{"durability": 5, "sound_event": "{sound}"}}]}},
        "minecraft:max_stack_size": 1
    }}}}}}"#
    )
}

fn beta() -> LoadOptions {
    LoadOptions {
        beta_apis: true,
        ..LoadOptions::default()
    }
}

#[test]
fn a_level_sound_event_and_a_sound_of_the_definitions_resolve() {
    for version in ["1.26.50", "beta"] {
        // An event of the game, in any case; a name of `sound_definitions.json`.
        for sound in ["record.cat", "Record.Cat", "demo.ping"] {
            let found = linked(
                &[(FILE, &sounding(version, sound))],
                &[DEFINITIONS],
                beta(),
                LinkOptions::default(),
            );
            assert_eq!(said(&found, &KINDS), [], "{version} {sound}: {found:#?}");
        }
    }
}

#[test]
fn a_sound_the_host_says_the_game_has_resolves() {
    let host = LoadOptions {
        beta_apis: true,
        ..hosted(&[("sound event", "host.sound")])
    };
    let found = linked(
        &[(FILE, &sounding("beta", "host.sound"))],
        &[],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &KINDS), [], "{found:#?}");
}

/// The game answers a name it lacks without a line, and no loader of these members logs one:
/// an information of ours.
#[test]
fn a_sound_nothing_provides_is_an_information_at_each_member_that_names_it() {
    for version in ["1.26.50", "beta"] {
        let found = linked(
            &[(FILE, &sounding(version, "demo.pong"))],
            &[DEFINITIONS],
            beta(),
            LinkOptions::default(),
        );
        let expected: Vec<_> = [
            "minecraft:record/sound_event",
            "minecraft:durability_sensor/durability_thresholds/0/sound_event",
            "minecraft:swing_sounds/attack_miss",
            "minecraft:swing_sounds/attack_hit",
            "minecraft:swing_sounds/attack_critical_hit",
            "minecraft:use_modifiers/start_sound",
        ]
        .into_iter()
        .filter(|path| version == "beta" || !path.starts_with("minecraft:record"))
        .map(|path| {
            one(
                "core/unknown_sound",
                Severity::Info,
                FILE,
                &format!("{COMPONENTS}/{path}"),
                "sound event",
                "demo.pong",
            )
        })
        .collect();
        assert_eq!(said(&found, &KINDS), expected, "{version}: {found:#?}");
        let finding = found
            .iter()
            .find(|finding| said_of(finding).4 == "sound event")
            .unwrap();
        assert_eq!(
            finding
                .location
                .pack
                .as_ref()
                .map(bedrock_addon::pack::PackRef::name),
            Some("bp 1")
        );
        assert_eq!(text(finding), None);
    }
}

/// A sound of the definitions is compared as written: another case is another name.
#[test]
fn a_sound_of_the_definitions_in_another_case_is_unknown() {
    let found = linked(
        &[(FILE, &sounding("1.26.50", "Demo.Ping"))],
        &[DEFINITIONS],
        LoadOptions::default(),
        LinkOptions::default(),
    );
    let expected: Vec<_> = [
        "minecraft:durability_sensor/durability_thresholds/0/sound_event",
        "minecraft:swing_sounds/attack_miss",
        "minecraft:swing_sounds/attack_hit",
        "minecraft:swing_sounds/attack_critical_hit",
        "minecraft:use_modifiers/start_sound",
    ]
    .into_iter()
    .map(|path| {
        one(
            "core/unknown_sound",
            Severity::Info,
            FILE,
            &format!("{COMPONENTS}/{path}"),
            "sound event",
            "Demo.Ping",
        )
    })
    .collect();
    assert_eq!(said(&found, &KINDS), expected);
}
