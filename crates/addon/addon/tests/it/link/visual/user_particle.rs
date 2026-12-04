//! `description.particle_effects` of a client entity, an attachable and an atomic client
//! entity (`src/pack/link/visual/user_particle.rs`): each value names a particle effect.

#[cfg(feature = "entity_client")]
mod client_entity {
    use bedrock_addon::load::LoadOptions;
    use bedrock_addon::pack::LinkOptions;

    use super::super::super::common::{game_link_with as link_with, hosted};
    use super::super::common::*;
    use client_entity_at as at;

    #[test]
    fn a_particle_a_pack_defines_resolves_in_lower_case() {
        let smoke = particle("demo:smoke");
        let found = ghost(
            r#""particle_effects": {"smoke": "demo:smoke", "upper": "Demo:Smoke"}"#,
            &[("particles/smoke.particle.json", &smoke)],
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_particle_nothing_defines_is_a_kept_error_with_the_game_s_text() {
        let smoke = particle("demo:smoke");
        let behavior = entity("demo:ghost");
        let text = entity_client(
            "demo:ghost",
            r#""particle_effects": {"smoke": "demo:smoke", "X": "Demo:Nope"}"#,
        );
        let found = link_with(
            &[("entities/ghost.json", &behavior)],
            &[(GHOST, &text), ("particles/smoke.particle.json", &smoke)],
            LoadOptions::default(),
            LinkOptions {
                lints: false,
                ..Default::default()
            },
        );
        assert_eq!(
            told(&found, "rp 2", GHOST),
            // The game logs the miss at level 3 and goes on with the next entry: a kept error.
            [says(
                WORDED,
                ERROR,
                &at("particle_effects/X"),
                "particle",
                "demo:nope"
            )]
        );
        // The file, then the value as written.
        assert_eq!(
            text_of(&found, GHOST, WORDED),
            "Entity .json 'entity/ghost.entity.json' referenced particle 'Demo:Nope' that doesn't exist"
        );
        // The entry skipped, the file kept.
        assert!(
            found
                .iter()
                .filter(|finding| finding.code.id() == WORDED)
                .all(|finding| finding.kept),
            "{found:#?}"
        );
    }

    #[test]
    fn a_particle_of_the_game_resolves_with_a_host_and_is_an_error_without_one() {
        let members = r#""particle_effects": {"smoke": "minecraft:basic_smoke_particle"}"#;
        let host = hosted(&[("particle", "minecraft:basic_smoke_particle")]);
        assert_eq!(ghost_with(members, &[], host, true), []);
        assert_eq!(
            ghost(members, &[]),
            [says(
                WORDED,
                ERROR,
                &at("particle_effects/smoke"),
                "particle",
                "minecraft:basic_smoke_particle"
            )]
        );
    }
}

#[cfg(feature = "attachable")]
mod attachable {
    use bedrock_addon::load::LoadOptions;

    use super::super::common::*;
    use attachable_at as at;

    #[test]
    fn a_particle_resolves_in_lower_case_and_one_nothing_defines_is_an_error() {
        let smoke = particle("demo:smoke");
        let found = wand_with(
            r#""particle_effects": {"smoke": "Demo:Smoke", "X": "demo:nope"}"#,
            &[("particles/smoke.particle.json", &smoke)],
            LoadOptions::default(),
            false,
        );
        assert_eq!(
            found,
            // Level 3, the entry skipped, the file kept.
            [says(
                WORDED,
                ERROR,
                &at("particle_effects/X"),
                "particle",
                "demo:nope"
            )]
        );
    }

    #[test]
    fn a_particle_nothing_defines_is_a_kept_error_with_the_game_s_text() {
        let wand = attachable(
            "example:wand",
            r#""particle_effects": {"x": "demo:nope", "smoke": "demo:smoke"}"#,
        );
        let smoke = particle("demo:smoke");
        let files = [
            (WAND, wand.as_str()),
            ("particles/smoke.particle.json", smoke.as_str()),
        ];
        let d = linked_in(&stack(&[pack(&files)]), WAND);
        expect(
            &d,
            WORDED,
            ERROR,
            "Entity .json 'attachables/wand.json' referenced particle 'demo:nope' that doesn't exist",
        );
        expect_at(&d, WORDED, ERROR, &at("particle_effects/x"));
        // Level 3, the entry skipped, the file kept: a kept error.
        assert!(d.iter().filter(|f| f.code.id() == WORDED).all(|f| f.kept));
        assert_eq!(kinds_of(&d), ["particle"]);
        assert_eq!(d.iter().filter(|f| f.code.id() == WORDED).count(), 1);
    }
}

#[cfg(feature = "entity_client_atomic")]
mod atomic {
    use bedrock_addon::load::LoadOptions;

    use super::super::common::*;
    use atomic_at as at;

    #[test]
    fn a_particle_is_looked_up_as_written_and_another_case_is_a_lint_note() {
        let smoke = particle("demo:smoke");
        let members = r#""particle_effects": {"smoke": "demo:smoke", "upper": "Demo:Smoke"}"#;
        let more = [("particles/smoke.particle.json", smoke.as_str())];
        assert_eq!(
            wisp(members, &more),
            [says(
                NOTE,
                INFO,
                &at("particle_effects/upper"),
                "particle",
                "Demo:Smoke"
            )]
        );
        assert_eq!(wisp_with(members, &more, LoadOptions::default(), false), []);
    }
}
