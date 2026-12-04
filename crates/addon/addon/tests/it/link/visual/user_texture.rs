//! `description.textures` of a client entity, an attachable and an atomic client entity
//! (`src/pack/link/visual/user_texture.rs`): each value is a texture path, handed to the
//! texture group as written.

#[cfg(feature = "entity_client")]
mod client_entity {
    use bedrock_addon::load::LoadOptions;
    use bedrock_addon::pack::LinkOptions;

    use super::super::super::common::{game_link_with as link_with, hosted};
    use super::super::common::*;
    use client_entity_at as at;

    const IMAGE: (&str, &str) = ("textures/entity/ghost.png", "an image; no load reads it");

    #[test]
    fn a_texture_a_pack_has_resolves_as_written() {
        let found = ghost(
            r#""textures": {"default": "textures/entity/ghost"}"#,
            &[IMAGE],
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_texture_no_pack_has_is_the_game_s_warning() {
        let behavior = entity("demo:ghost");
        let text = entity_client(
            "demo:ghost",
            r#""textures": {"default": "textures/entity/ghost", "Other": "textures/entity/nope"}"#,
        );
        let found = link_with(
            &[("entities/ghost.json", &behavior)],
            &[(GHOST, &text), IMAGE],
            LoadOptions::default(),
            // the game's content-log warning, told without the lints too
            LinkOptions {
                lints: false,
                ..Default::default()
            },
        );
        assert_eq!(
            told(&found, "rp 2", GHOST),
            [says(
                "core/texture_not_found_worded",
                WARNING,
                &at("textures/Other"),
                "texture",
                "textures/entity/nope"
            )]
        );
    }

    /// A dedicated server reads no client entity, so a server-side link says nothing of its
    /// textures; the same world linked as the client tells the miss.
    #[test]
    fn a_server_side_link_tells_no_texture_miss() {
        let behavior = entity("demo:ghost");
        let text = entity_client(
            "demo:ghost",
            r#""textures": {"default": "textures/entity/nope"}"#,
        );
        let linked = |client: bool| {
            let found = link_with(
                &[("entities/ghost.json", &behavior)],
                &[(GHOST, &text)],
                LoadOptions::default(),
                LinkOptions {
                    client,
                    ..Default::default()
                },
            );
            told(&found, "rp 2", GHOST)
        };
        assert_eq!(linked(false), [], "a server-side link tells a texture miss");
        assert_eq!(
            linked(true),
            [says(
                "core/texture_not_found_worded",
                WARNING,
                &at("textures/default"),
                "texture",
                "textures/entity/nope"
            )]
        );
    }

    /// The text is the texture-set loader's, which the client entity's load reaches
    /// (the game's texture-set loader, logging at level 2).
    #[test]
    fn the_finding_carries_the_texture_set_loader_s_text() {
        let found = link_with(
            &[("entities/ghost.json", &entity("demo:ghost"))],
            &[
                (
                    GHOST,
                    &entity_client(
                        "demo:ghost",
                        r#""textures": {"default": "textures/entity/nope"}"#,
                    ),
                ),
                IMAGE,
            ],
            LoadOptions::default(),
            LinkOptions {
                lints: false,
                ..Default::default()
            },
        );
        let texts: Vec<String> = found
            .iter()
            .filter(|f| f.code.id() == "core/texture_not_found_worded")
            .map(|f| f.code.to_string())
            .collect();
        assert_eq!(
            texts,
            ["Failed to find either texture set or image file of name (textures/entity/nope)"]
        );
    }

    /// The path is handed on as written: nothing lower-cases it.
    #[test]
    fn a_texture_path_is_not_lower_cased() {
        let found = ghost(
            r#""textures": {"default": "Textures/Entity/Ghost"}"#,
            &[IMAGE],
        );
        assert_eq!(
            found,
            [says(
                "core/texture_not_found_worded",
                WARNING,
                &at("textures/default"),
                "texture",
                "Textures/Entity/Ghost"
            )]
        );
    }

    /// A texture set that did not load is a texture the stack has: the load reported it.
    #[test]
    fn a_texture_set_that_did_not_load_is_not_reported_again() {
        let found = ghost(
            r#""textures": {"default": "textures/entity/ghost"}"#,
            &[("textures/entity/ghost.texture_set.json", "{")],
        );
        assert_eq!(found, []);
    }

    /// The name of an atlas (`atlas.shield`, as the game's own shield attachable writes it;
    /// `atlas.terrain`, `atlas.items`) is no file of a pack: it is not judged. Only the
    /// prefix makes a name one.
    #[test]
    fn the_name_of_an_atlas_is_no_texture_path_and_is_not_judged() {
        let found = ghost(
            r#""textures": {"pattern": "atlas.shield", "terrain": "atlas.terrain", "a": "atlas", "b": "atlases/shield", "c": "Atlas.shield"}"#,
            &[],
        );
        let missing = |member: &str, path: &str| {
            says(
                "core/texture_not_found_worded",
                WARNING,
                &at(member),
                "texture",
                path,
            )
        };
        assert_eq!(
            found,
            [
                missing("textures/a", "atlas"),
                missing("textures/b", "atlases/shield"),
                missing("textures/c", "Atlas.shield"),
            ]
        );
    }

    #[test]
    fn a_texture_of_the_game_resolves_with_a_host_and_is_a_warning_without_one() {
        let members = r#""textures": {"default": "textures/entity/pig/pig"}"#;
        let host = hosted(&[("texture", "textures/entity/pig/pig")]);
        assert_eq!(ghost_with(members, &[], host, true), []);
        assert_eq!(
            ghost(members, &[]),
            [says(
                "core/texture_not_found_worded",
                WARNING,
                &at("textures/default"),
                "texture",
                "textures/entity/pig/pig"
            )]
        );
    }
}

#[cfg(feature = "attachable")]
#[test]
fn an_attachable_s_texture_no_pack_has_is_the_game_s_warning() {
    use super::common::*;
    let found = wand_with(
        r#""textures": {"default": "textures/entity/wand", "Other": "textures/entity/nope"}"#,
        &[("textures/entity/wand.png", "an image")],
        bedrock_addon::load::LoadOptions::default(),
        // the game's content-log warning, told without the lints too
        false,
    );
    assert_eq!(
        found,
        [says(
            "core/texture_not_found_worded",
            WARNING,
            &attachable_at("textures/Other"),
            "texture",
            "textures/entity/nope"
        )]
    );
}

#[cfg(feature = "entity_client_atomic")]
#[test]
fn an_atomic_client_entity_s_texture_no_pack_has_is_the_game_s_warning() {
    use super::common::*;
    let found = wisp_with(
        r#""textures": {"default": "textures/entity/wisp", "other": "textures/entity/nope"}"#,
        &[("textures/entity/wisp.png", "an image")],
        bedrock_addon::load::LoadOptions::default(),
        // the game's content-log warning, told without the lints too
        false,
    );
    assert_eq!(
        found,
        [says(
            "core/texture_not_found_worded",
            WARNING,
            &atomic_at("textures/other"),
            "texture",
            "textures/entity/nope"
        )]
    );
}
