//! `description.animations` of a client entity, an attachable and an atomic client entity
//! (`src/pack/link/visual/user_animation.rs`): each value names an animation or an animation
//! controller of the resource stack. The game resolves it when it plays and logs nothing: a
//! note.

#[cfg(feature = "entity_client")]
mod client_entity {
    use bedrock_addon::id::EntityId;
    use bedrock_addon::load::LoadOptions;
    use bedrock_addon::pack::LinkOptions;

    use super::super::super::common::{game_link_with as link_with, hosted};
    use super::super::common::*;
    use client_entity_at as at;

    const FILES: [&str; 2] = [
        "animations/ghost.animation.json",
        "animation_controllers/ghost.animation_controllers.json",
    ];

    #[test]
    fn an_animation_and_a_controller_a_pack_defines_resolve_by_their_prefix_in_lower_case() {
        let float = animation("animation.ghost.float", "");
        let moves = animation_controller("controller.animation.ghost.move", "");
        let found = ghost(
            r#""animations": {"float": "Animation.Ghost.Float", "move": "Controller.Animation.Ghost.Move", "neither": "ghost.neither"}"#,
            &[(FILES[0], &float), (FILES[1], &moves)],
        );
        // A value with neither prefix is ignored by the game, and by us.
        assert_eq!(found, []);
    }

    #[test]
    fn an_animation_nothing_defines_is_a_lint_note() {
        let float = animation("animation.ghost.float", "");
        let moves = animation_controller("controller.animation.ghost.move", "");
        let more = [(FILES[0], float.as_str()), (FILES[1], moves.as_str())];
        // An animation does not answer for a controller of the same name, nor a controller
        // for an animation.
        let members = r#""animations": {"A": "Animation.Ghost.Nope", "b": "controller.animation.ghost.float", "c": "animation.ghost.move"}"#;
        assert_eq!(
            ghost(members, &more),
            [
                says(
                    NOTE,
                    INFO,
                    &at("animations/A"),
                    "animation",
                    "animation.ghost.nope"
                ),
                says(
                    NOTE,
                    INFO,
                    &at("animations/b"),
                    "animation",
                    "controller.animation.ghost.float"
                ),
                says(
                    NOTE,
                    INFO,
                    &at("animations/c"),
                    "animation",
                    "animation.ghost.move"
                ),
            ]
        );
        assert_eq!(
            ghost_with(members, &more, LoadOptions::default(), false),
            []
        );
    }

    #[test]
    fn an_animation_of_the_game_resolves_with_a_host_and_is_a_note_without_one() {
        let members = r#""animations": {"base": "animation.humanoid.base_pose"}"#;
        let host = hosted(&[("animation", "animation.humanoid.base_pose")]);
        assert_eq!(ghost_with(members, &[], host, true), []);
        assert_eq!(
            ghost(members, &[]),
            [says(
                NOTE,
                INFO,
                &at("animations/base"),
                "animation",
                "animation.humanoid.base_pose"
            )]
        );
    }

    /// A document older than 1.10.0 lists its controllers in `animation_controllers`: the
    /// finding is where the file has the name.
    #[test]
    fn a_controller_of_a_1_8_document_is_told_where_the_file_has_it() {
        let behavior = entity("demo:ghost");
        let moves = animation_controller("controller.animation.ghost.move", "");
        let text = r#"{"format_version": "1.8.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost", "animations": {"float": "animation.ghost.nope"}, "animation_controllers": [{"move": "controller.animation.ghost.move"}, {"turn": "controller.animation.ghost.nope"}]}}}"#;
        let found = link_with(
            &[("entities/ghost.json", &behavior)],
            &[(GHOST, text), (FILES[1], &moves)],
            LoadOptions::default(),
            LinkOptions::default(),
        );
        assert_eq!(
            told(&found, "rp 2", GHOST),
            [
                says(
                    NOTE,
                    INFO,
                    &at("animations/float"),
                    "animation",
                    "animation.ghost.nope"
                ),
                says(
                    NOTE,
                    INFO,
                    &at("animation_controllers/1/turn"),
                    "animation",
                    "controller.animation.ghost.nope"
                ),
            ]
        );
    }

    #[test]
    fn an_animation_or_controller_nothing_defines_is_a_note_and_its_entry_is_kept() {
        // The prefix of the value, in lower case, picks the kind it is looked up as
        // (`EntityClient::animation_kind`); a value with neither prefix is ignored silently.
        // Nothing defined: a note each, entries kept.
        let text = entity_client(
            "demo:ghost",
            r#""animations": {"float": "Animation.Ghost.Float", "move": "Controller.Animation.Ghost.Move", "nope": "animation.ghost.nope", "nope_too": "controller.animation.ghost.nope", "neither": "ghost.neither"}"#,
        );
        let float = animation("animation.ghost.float", "");
        let moves = animation_controller("controller.animation.ghost.move", "");
        let behavior = entity("demo:ghost");
        let set = shipped_world(
            &[("entities/ghost.json", &behavior)],
            &[
                (GHOST, text.as_str()),
                (FILES[0], float.as_str()),
                (FILES[1], moves.as_str()),
            ],
        );
        let d = linked_in(&set, GHOST);
        expect_at(&d, NOTE, INFO, &at("animations/nope"));
        expect_at(&d, NOTE, INFO, &at("animations/nope_too"));
        assert_eq!(
            unresolved_names(&d),
            ["animation.ghost.nope", "controller.animation.ghost.nope"],
            "{}",
            lines(&d).join("\n")
        );
        assert!(d.iter().all(|f| f.severity < WARNING));
        let entities = set.resource.entities_client();
        let ghost = entities.get(&EntityId::parse("demo:ghost")).unwrap();
        assert_eq!(
            ghost.description.slots.animations.as_ref().unwrap().len(),
            5
        );
    }
}

#[cfg(feature = "attachable")]
mod attachable {
    use bedrock_addon::id::AttachableId;
    use bedrock_addon::load::LoadOptions;

    use super::super::common::*;
    use attachable_at as at;

    const FILES: [&str; 2] = [
        "animations/wand.animation.json",
        "animation_controllers/wand.animation_controllers.json",
    ];

    #[test]
    fn an_animation_resolves_by_its_prefix_and_one_nothing_defines_is_a_lint_note() {
        let hold = animation("animation.wand.hold", "");
        let moves = animation_controller("controller.animation.wand.move", "");
        let members = r#""animations": {"hold": "Animation.Wand.Hold", "move": "Controller.Animation.Wand.Move", "neither": "wand.neither", "N": "animation.wand.nope", "c": "controller.animation.wand.hold"}"#;
        let more = [(FILES[0], hold.as_str()), (FILES[1], moves.as_str())];
        assert_eq!(
            wand(members, &more),
            [
                says(
                    NOTE,
                    INFO,
                    &at("animations/N"),
                    "animation",
                    "animation.wand.nope"
                ),
                says(
                    NOTE,
                    INFO,
                    &at("animations/c"),
                    "animation",
                    "controller.animation.wand.hold"
                ),
            ]
        );
        assert_eq!(wand_with(members, &more, LoadOptions::default(), false), []);
    }

    #[test]
    fn an_animation_nothing_defines_is_noted_as_the_kind_its_prefix_names() {
        // The prefix of the value, in lower case, picks the kind it is looked up as; a value
        // with neither prefix is ignored silently. Nothing defined: a note each, entries kept.
        let hold = animation("animation.wand.hold", "");
        let moves = animation_controller("controller.animation.wand.move", "");
        let wand = attachable(
            "example:wand",
            r#""animations": {"hold": "Animation.Wand.Hold", "move": "Controller.Animation.Wand.Move", "nope": "animation.wand.nope", "nope_too": "controller.animation.wand.nope", "neither": "wand.neither"}"#,
        );
        let files = [
            (WAND, wand.as_str()),
            (FILES[0], hold.as_str()),
            (FILES[1], moves.as_str()),
        ];
        let set = stack(&[pack(&files)]);
        let d = linked_in(&set, WAND);
        expect_at(&d, NOTE, INFO, &at("animations/nope"));
        expect_at(&d, NOTE, INFO, &at("animations/nope_too"));
        assert_eq!(
            unresolved_names(&d),
            ["animation.wand.nope", "controller.animation.wand.nope"],
            "{}",
            lines(&d).join("\n")
        );
        assert_eq!(kinds_of(&d), ["animation", "animation"]);
        assert!(d.iter().all(|f| f.severity < WARNING));
        // An animation is no animation controller of the same name, and the other way round.
        let wand = attachable(
            "example:wand",
            r#""animations": {"a": "animation.wand.move", "b": "controller.animation.wand.hold"}"#,
        );
        let crossed = [
            (WAND, wand.as_str()),
            (FILES[0], hold.as_str()),
            (FILES[1], moves.as_str()),
        ];
        assert_eq!(
            unresolved_names(&linked_in(&stack(&[pack(&crossed)]), WAND)),
            ["animation.wand.move", "controller.animation.wand.hold"]
        );
        let attachables = set.resource.attachables();
        let own = attachables
            .get(&AttachableId::parse("example:wand"))
            .unwrap();
        assert_eq!(own.description.slots.animations.as_ref().unwrap().len(), 5);
    }
}

#[cfg(feature = "entity_client_atomic")]
mod atomic {
    use bedrock_addon::load::LoadOptions;

    use super::super::common::*;
    use atomic_at as at;

    const FILES: [&str; 2] = [
        "animations/wisp.animation.json",
        "animation_controllers/wisp.animation_controllers.json",
    ];

    /// The link findings of an atomic document with `members` beside the animation
    /// `animation.wisp.float` and the controller `controller.animation.wisp.move`.
    fn linked_beside_both(members: &str) -> bedrock_addon::diagnostic::Diagnostics {
        let text = atomic("demo:wisp", members);
        let float = animation("animation.wisp.float", "");
        let moves = animation_controller("controller.animation.wisp.move", "");
        linked_in(
            &stack(&[pack(&[
                (WISP, text.as_str()),
                (FILES[0], float.as_str()),
                (FILES[1], moves.as_str()),
            ])]),
            WISP,
        )
    }

    #[test]
    fn an_animation_is_looked_up_as_written_and_one_nothing_defines_is_a_lint_note() {
        let float = animation("animation.wisp.float", "");
        let members = r#""animations": {"float": "animation.wisp.float", "upper": "Animation.Wisp.Float", "c": "controller.animation.wisp.nope"}"#;
        let more = [(FILES[0], float.as_str())];
        // A value whose prefix is in another case has neither prefix: ignored.
        assert_eq!(
            wisp(members, &more),
            [says(
                NOTE,
                INFO,
                &at("animations/c"),
                "animation",
                "controller.animation.wisp.nope"
            )]
        );
        assert_eq!(wisp_with(members, &more, LoadOptions::default(), false), []);
    }

    /// One unknown animation and one unknown controller, each beside a defined one: a note at
    /// the entry, and the document loads (info, because the atomic callback has no load-time
    /// check).
    #[test]
    fn an_animation_or_controller_nothing_defines_is_a_note_at_its_entry() {
        one_note(
            &linked_beside_both(
                r#""animations": {"float": "animation.wisp.float", "nope": "animation.wisp.nope"}"#,
            ),
            &at("animations/nope"),
            "animation.wisp.nope",
        );
        one_note(
            &linked_beside_both(
                r#""animations": {"move": "controller.animation.wisp.move", "nope": "controller.animation.wisp.nope"}"#,
            ),
            &at("animations/nope"),
            "controller.animation.wisp.nope",
        );
    }

    /// An animation is no animation controller of the same name, and the other way round.
    #[test]
    fn an_animation_is_no_animation_controller_of_the_same_name() {
        let d = linked_beside_both(
            r#""animations": {"a": "animation.wisp.move", "b": "controller.animation.wisp.float"}"#,
        );
        assert_eq!(
            unresolved_names(&d),
            ["animation.wisp.move", "controller.animation.wisp.float"]
        );
    }
}
