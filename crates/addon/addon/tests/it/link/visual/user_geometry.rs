//! `description.geometry` of a client entity, an attachable and an atomic client entity
//! (`src/pack/link/visual/user_geometry.rs`): each value names a geometry. The game resolves it
//! when it draws and logs nothing: a note. And the names inside a geometry that nothing
//! resolves.

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail};
use bedrock_addon::load::LoadOptions;

use super::super::common::{in_file, stacks};

/// A face's `material_instance` names a material instance of the block that uses the
/// geometry, and a texture mesh's `texture` a texture slot of its user: neither the load nor
/// the link pass resolves them.
#[test]
fn a_face_material_instance_and_a_texture_mesh_texture_of_a_geometry_are_not_checked() {
    const FILE: &str = "models/entity/x.geo.json";
    let text = r#"{"format_version": "1.16.0", "minecraft:geometry": [{"description": {"identifier": "geometry.x", "texture_width": 16, "texture_height": 16}, "bones": [{"name": "root", "cubes": [{"origin": [0, 0, 0], "size": [1, 1, 1], "uv": {"north": {"uv": [0, 0], "material_instance": "no_such_instance"}}}], "texture_meshes": [{"texture": "no_such_texture", "position": [0, 0, 0]}]}]}]}"#;
    let set = stacks(&[], &[(FILE, text)], LoadOptions::default());
    let geometries = set.resource.geometries();
    assert_eq!(geometries.len(), 1, "the geometry loads");
    let is_reference = |finding: &Diagnostic| {
        matches!(
            finding.detail.as_deref(),
            Some(DiagnosticDetail::Reference { .. })
        )
    };
    let of_the_load: Vec<&Diagnostic> = geometries
        .iter()
        .flat_map(|(_, document)| document.diagnostics().iter())
        .chain(geometries.diagnostics())
        .filter(|finding| is_reference(finding))
        .collect();
    assert_eq!(of_the_load, Vec::<&Diagnostic>::new());
    let linked = set.link();
    assert!(!in_file(&linked, FILE).into_iter().any(is_reference));
}

#[cfg(feature = "entity_client")]
mod client_entity {
    use bedrock_addon::id::EntityId;
    use bedrock_addon::load::LoadOptions;

    use super::super::super::common::hosted;
    use super::super::common::*;
    use client_entity_at as at;

    #[test]
    fn a_geometry_a_pack_defines_resolves_in_lower_case() {
        let model = geometry("geometry.ghost");
        let found = ghost(
            r#""geometry": {"default": "geometry.ghost", "upper": "Geometry.Ghost"}"#,
            &[("models/entity/ghost.geo.json", &model)],
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_geometry_nothing_defines_is_a_lint_note() {
        let model = geometry("geometry.ghost");
        let members = r#""geometry": {"default": "geometry.ghost", "Other": "Geometry.Nope"}"#;
        let more = [("models/entity/ghost.geo.json", model.as_str())];
        assert_eq!(
            ghost(members, &more),
            [says(
                NOTE,
                INFO,
                &at("geometry/Other"),
                "geometry",
                "geometry.nope"
            )]
        );
        assert_eq!(
            ghost_with(members, &more, LoadOptions::default(), false),
            []
        );
    }

    #[test]
    fn a_geometry_of_the_game_resolves_with_a_host_and_is_a_note_without_one() {
        let members = r#""geometry": {"default": "geometry.humanoid"}"#;
        let host = hosted(&[("geometry", "geometry.humanoid")]);
        assert_eq!(ghost_with(members, &[], host, true), []);
        assert_eq!(
            ghost(members, &[]),
            [says(
                NOTE,
                INFO,
                &at("geometry/default"),
                "geometry",
                "geometry.humanoid"
            )]
        );
    }

    #[test]
    fn a_geometry_nothing_defines_is_a_note_and_its_entry_is_kept_as_written() {
        // The value is looked up in lower case; a geometry nothing defines is kept, and the
        // game logs nothing (it resolves lazily): a note.
        let text = entity_client(
            "demo:ghost",
            r#""geometry": {"default": "Geometry.Ghost", "other": "Geometry.Nope"}"#,
        );
        let model = geometry("geometry.ghost");
        let behavior = entity("demo:ghost");
        let set = shipped_world(
            &[("entities/ghost.json", &behavior)],
            &[
                (GHOST, text.as_str()),
                ("models/entity/ghost.geo.json", model.as_str()),
            ],
        );
        let d = linked_in(&set, GHOST);
        one_lazy_reference(&d, &at("geometry/other"), "geometry.nope");
        // The entry is kept as written.
        let entities = set.resource.entities_client();
        let ghost = entities.get(&EntityId::parse("demo:ghost")).unwrap();
        assert_eq!(
            ghost.description.slots.geometry["other"].as_str(),
            "Geometry.Nope"
        );
    }
}

#[cfg(feature = "attachable")]
mod attachable {
    use bedrock_addon::diagnostic::Kind;
    use bedrock_addon::id::AttachableId;
    use bedrock_addon::load::LoadOptions;

    use super::super::super::common::hosted;
    use super::super::common::*;
    use attachable_at as at;

    #[test]
    fn a_geometry_resolves_in_lower_case_and_one_nothing_defines_is_a_lint_note() {
        let model = geometry("geometry.wand");
        let members = r#""geometry": {"default": "Geometry.Wand", "Other": "Geometry.Nope"}"#;
        let more = [("models/entity/wand.geo.json", model.as_str())];
        assert_eq!(
            wand(members, &more),
            [says(
                NOTE,
                INFO,
                &at("geometry/Other"),
                "geometry",
                "geometry.nope"
            )]
        );
        assert_eq!(wand_with(members, &more, LoadOptions::default(), false), []);
        let host = hosted(&[("geometry", "geometry.nope"), ("item", "example:wand")]);
        assert_eq!(wand_with(members, &more, host, true), []);
    }

    #[test]
    fn a_geometry_nothing_defines_is_a_note_and_its_entry_is_kept_as_written() {
        // The value is looked up in lower case; a geometry nothing defines is kept, and the
        // game logs nothing (it resolves lazily): a note.
        let wand = attachable(
            "example:wand",
            r#""geometry": {"default": "Geometry.Wand", "other": "Geometry.Nope"}"#,
        );
        let model = geometry("geometry.wand");
        let files = [
            (WAND, wand.as_str()),
            ("models/entity/wand.geo.json", model.as_str()),
        ];
        let set = stack(&[pack(&files)]);
        let d = linked_in(&set, WAND);
        one_lazy_reference(&d, &at("geometry/other"), "geometry.nope");
        assert_eq!(kinds_of(&d), ["geometry"]);
        // The entry is kept as written.
        let attachables = set.resource.attachables();
        let own = attachables
            .get(&AttachableId::parse("example:wand"))
            .unwrap();
        assert_eq!(
            own.description.slots.geometry["other"].as_str(),
            "Geometry.Nope"
        );
        // With every geometry defined nothing is said.
        let wand = attachable(
            "example:wand",
            r#""geometry": {"default": "geometry.wand"}"#,
        );
        let files = [
            (WAND, wand.as_str()),
            ("models/entity/wand.geo.json", model.as_str()),
        ];
        bedrock_addon_test_support::none_of_kind(
            &linked_in(&stack(&[pack(&files)]), WAND),
            Kind::UnresolvedReference,
        );
    }
}

#[cfg(feature = "entity_client_atomic")]
mod atomic {
    use bedrock_addon::load::LoadOptions;

    use super::super::common::*;
    use atomic_at as at;

    /// The geometry kind compares without case wherever it is looked up.
    #[test]
    fn a_geometry_in_another_case_resolves_and_one_nothing_defines_is_a_lint_note() {
        let model = geometry("geometry.wisp");
        let members = r#""geometry": {"default": "geometry.wisp", "upper": "Geometry.Wisp", "other": "Geometry.Nope"}"#;
        let more = [("models/entity/wisp.geo.json", model.as_str())];
        assert_eq!(
            wisp(members, &more),
            [says(
                NOTE,
                INFO,
                &at("geometry/other"),
                "geometry",
                "Geometry.Nope"
            )]
        );
        assert_eq!(wisp_with(members, &more, LoadOptions::default(), false), []);
    }
}
