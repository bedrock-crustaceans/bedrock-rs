//! `description.sound_effects` of a client entity or an atomic client entity
//! (`src/pack/link/visual/user_sound.rs`): each value names a sound event, used as written. The
//! game checks nothing when it loads: a note. An attachable's are not checked.

#[cfg(feature = "entity_client")]
mod client_entity {
    use bedrock_addon::load::LoadOptions;

    use super::super::super::common::hosted;
    use super::super::common::*;
    use client_entity_at as at;

    const FILE: &str = "sounds/sound_definitions.json";

    #[test]
    fn a_sound_event_a_pack_defines_resolves() {
        let sounds = sound_definitions("ghost.hum");
        let found = ghost(
            r#""sound_effects": {"hum": "ghost.hum"}"#,
            &[(FILE, &sounds), SOUND_FILE],
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_sound_event_nothing_defines_is_a_lint_note_as_written() {
        let sounds = sound_definitions("ghost.hum");
        let more = [(FILE, sounds.as_str()), SOUND_FILE];
        // The value is used as written: another case is another name.
        let members =
            r#""sound_effects": {"hum": "ghost.hum", "Upper": "Ghost.Hum", "s": "ghost.nope"}"#;
        assert_eq!(
            ghost(members, &more),
            [
                says(
                    "core/unknown_sound",
                    INFO,
                    &at("sound_effects/Upper"),
                    "sound event",
                    "Ghost.Hum"
                ),
                says(
                    "core/unknown_sound",
                    INFO,
                    &at("sound_effects/s"),
                    "sound event",
                    "ghost.nope"
                ),
            ]
        );
        assert_eq!(
            ghost_with(members, &more, LoadOptions::default(), false),
            []
        );
    }

    #[test]
    fn a_sound_event_of_the_game_resolves_with_a_host_and_is_a_note_without_one() {
        let members = r#""sound_effects": {"click": "random.click"}"#;
        let host = hosted(&[("sound event", "random.click")]);
        assert_eq!(ghost_with(members, &[], host, true), []);
        assert_eq!(
            ghost(members, &[]),
            [says(
                "core/unknown_sound",
                INFO,
                &at("sound_effects/click"),
                "sound event",
                "random.click"
            )]
        );
    }
}

/// The rule reads no attachable: an attachable's `sound_effects` are not resolved.
#[cfg(feature = "attachable")]
#[test]
fn the_sound_effects_of_an_attachable_are_not_checked() {
    use super::common::wand;
    assert_eq!(wand(r#""sound_effects": {"s": "wand.nope"}"#, &[]), []);
}

#[cfg(feature = "entity_client_atomic")]
mod atomic {
    use bedrock_addon::load::LoadOptions;

    use super::super::common::*;
    use atomic_at as at;

    #[test]
    fn a_sound_event_nothing_defines_is_a_lint_note() {
        let sounds = sound_definitions("wisp.hum");
        let members = r#""sound_effects": {"hum": "wisp.hum", "s": "wisp.nope"}"#;
        let more = [
            ("sounds/sound_definitions.json", sounds.as_str()),
            SOUND_FILE,
        ];
        assert_eq!(
            wisp(members, &more),
            [says(
                "core/unknown_sound",
                INFO,
                &at("sound_effects/s"),
                "sound event",
                "wisp.nope"
            )]
        );
        assert_eq!(wisp_with(members, &more, LoadOptions::default(), false), []);
    }
}
