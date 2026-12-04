//! `description.materials` and `description.render_controllers` of a client entity, an
//! attachable and an atomic client entity (`src/pack/link/visual/user_render.rs`): each names
//! a material or a render controller; and the render-controller features an atomic client
//! entity cannot use.

#[cfg(feature = "entity_client")]
mod client_entity {
    use bedrock_addon::load::LoadOptions;
    use bedrock_addon::pack::LinkOptions;

    use super::super::super::common::{game_link_with as link_with, hosted};
    use super::super::common::*;
    use client_entity_at as at;

    #[test]
    fn a_material_a_pack_defines_resolves_in_lower_case() {
        let file = materials(ENTITY_MATERIAL);
        let found = ghost(
            r#""materials": {"default": "entity_alphatest", "upper": "Entity_AlphaTest"}"#,
            &[FANCY, ("materials/entity.material", &file)],
        );
        assert_eq!(found, []);
    }

    /// The game logs the miss at level 3, skips the entry and goes on with the
    /// file: a kept error.
    #[test]
    fn a_material_nothing_defines_is_a_kept_error_with_the_game_s_text() {
        let file = materials(ENTITY_MATERIAL);
        let behavior = entity("demo:ghost");
        let text = entity_client(
            "demo:ghost",
            r#""materials": {"default": "entity_alphatest", "Other": "No_Such_Material"}"#,
        );
        let found = link_with(
            &[("entities/ghost.json", &behavior)],
            &[(GHOST, &text), FANCY, ("materials/entity.material", &file)],
            LoadOptions::default(),
            // An error is no lint.
            LinkOptions {
                lints: false,
                ..Default::default()
            },
        );
        assert_eq!(
            told(&found, "rp 2", GHOST),
            [says(
                WORDED,
                ERROR,
                &at("materials/Other"),
                "material",
                "no_such_material"
            )]
        );
        assert!(
            found
                .iter()
                .filter(|finding| finding.code.id() == WORDED)
                .all(|finding| finding.kept),
            "{found:#?}"
        );
        assert_eq!(
            text_of(&found, GHOST, WORDED),
            "Material \"no_such_material\" is referenced in file \"entity/ghost.entity.json\" but not defined."
        );
    }

    /// A `.material` file creates materials only when a list file names it.
    #[test]
    fn a_material_of_a_file_no_list_names_is_not_defined() {
        let listed = materials(ENTITY_MATERIAL);
        let unlisted = materials(r#""decoy": {"vertexShader": "shaders/entity.vertex"}"#);
        let found = ghost(
            r#""materials": {"default": "entity_alphatest", "other": "decoy"}"#,
            &[
                FANCY,
                ("materials/entity.material", &listed),
                ("materials/other.material", &unlisted),
            ],
        );
        assert_eq!(
            found,
            [says(
                WORDED,
                ERROR,
                &at("materials/other"),
                "material",
                "decoy"
            )]
        );
    }

    /// The rule runs against the stack's material index: a stack that creates no material
    /// (a pack loaded without the game's `materials/`) has none, and nothing is judged. A
    /// host that answers for the game's materials is an index.
    #[test]
    fn a_stack_that_creates_no_material_has_no_index_and_no_material_is_judged() {
        let members = r#""materials": {"default": "entity_alphatest"}"#;
        assert_eq!(ghost(members, &[]), []);
        // A `.material` file no list names creates nothing.
        let unlisted = materials(ENTITY_MATERIAL);
        assert_eq!(
            ghost(
                r#""materials": {"default": "nope"}"#,
                &[("materials/entity.material", &unlisted)]
            ),
            []
        );
        let host = hosted(&[("material", "another")]);
        assert_eq!(
            ghost_with(members, &[], host, true),
            [says(
                WORDED,
                ERROR,
                &at("materials/default"),
                "material",
                "entity_alphatest"
            )]
        );
    }

    #[test]
    fn a_material_of_the_game_resolves_with_a_host_and_is_an_error_without_one() {
        let members = r#""materials": {"default": "entity_emissive", "spider": "Spider"}"#;
        // The skinning variant alone answers for its name.
        let host = hosted(&[
            ("material", "entity_emissive"),
            ("material", "spider.skinning"),
        ]);
        assert_eq!(ghost_with(members, &[], host, true), []);
        let file = materials(ENTITY_MATERIAL);
        let found = ghost(members, &[FANCY, ("materials/entity.material", &file)]);
        assert_eq!(
            found,
            [
                says(
                    WORDED,
                    ERROR,
                    &at("materials/default"),
                    "material",
                    "entity_emissive"
                ),
                says(WORDED, ERROR, &at("materials/spider"), "material", "spider"),
            ]
        );
    }

    #[test]
    fn a_material_whose_shader_is_no_actor_shader_is_an_invalid_reference() {
        let file = materials(&format!(
            r#"{ENTITY_MATERIAL}, "banner_pole": {{"vertexShader": "shaders/banner.vertex"}}, "pattern_mat": {{"vertexShader": "shaders/pattern.vertex"}}, "my_mat": {{"vertexShader": "shaders/my.vertex"}}"#
        ));
        let behavior = entity("demo:ghost");
        let text = entity_client(
            "demo:ghost",
            r#""materials": {"a": "entity_alphatest", "b": "banner_pole", "c": "pattern_mat", "D": "My_Mat"}"#,
        );
        let found = link_with(
            &[("entities/ghost.json", &behavior)],
            &[(GHOST, &text), FANCY, ("materials/entity.material", &file)],
            LoadOptions::default(),
            LinkOptions {
                lints: false,
                ..Default::default()
            },
        );
        assert_eq!(
            told(&found, "rp 2", GHOST),
            // The game logs the shader at level 3 and falls back to the `Actor` variant: a
            // kept error.
            [says(
                "core/invalid_reference_worded",
                ERROR,
                &at("materials/D"),
                "material",
                "my_mat"
            )]
        );
        assert_eq!(
            text_of(&found, GHOST, "core/invalid_reference_worded"),
            "Material shader \"shaders/my.vertex\" cannot be assigned to an entity"
        );
    }

    /// A material whose chain names no vertex shader has no shader that could be the wrong
    /// one: nothing is said.
    #[test]
    fn a_material_without_a_vertex_shader_is_not_judged() {
        // Not written at all, inherited unwritten, and written as the empty text.
        let file = materials(
            r#""bare": {"+defines": ["FANCY"]}, "child:bare": {}, "empty": {"vertexShader": ""}"#,
        );
        let found = ghost(
            r#""materials": {"a": "bare", "b": "child", "c": "empty"}"#,
            &[FANCY, ("materials/entity.material", &file)],
        );
        assert_eq!(found, []);
    }

    /// A material the stack does not define has no shader to judge: the miss alone is told.
    #[test]
    fn a_material_nothing_defines_is_not_judged_by_its_shader() {
        let file = materials(ENTITY_MATERIAL);
        let found = ghost(
            r#""materials": {"default": "my_mat"}"#,
            &[FANCY, ("materials/entity.material", &file)],
        );
        let codes: Vec<&str> = found.iter().map(|said| said.0).collect();
        assert_eq!(codes, [WORDED]);
    }

    #[test]
    fn a_material_the_game_s_entity_file_does_not_define_is_an_error_with_the_game_s_text() {
        let entity = thing("no_such_material");
        let set = material_world(
            &material_fixture("vanilla/entity.material"),
            &[(THING, &entity)],
        );
        assert!(
            !set.resource
                .materials()
                .contains(&bedrock_addon::id::MaterialId::parse("no_such_material"))
        );
        let d = set.link();
        assert_eq!(
            found_at(&d, THING),
            [(
                WORDED,
                ERROR,
                format!(
                    "Material \"no_such_material\" is referenced in file \"{THING}\" but not defined."
                )
            )]
        );
    }

    #[test]
    fn a_material_of_either_switchable_group_or_a_variant_is_defined() {
        // A name the common group, the fancy group or the sad group has is defined; the
        // skinning variants are names of the index too.
        for name in [
            "entity_alphatest",
            "entity.skinning",
            "entity_static.skinning_color",
        ] {
            let entity = thing(name);
            let set = material_world(
                &material_fixture("vanilla/entity.material"),
                &[(THING, &entity)],
            );
            assert!(
                set.resource
                    .materials()
                    .contains(&bedrock_addon::id::MaterialId::parse(name)),
                "{name}"
            );
            let d = set.link();
            assert_eq!(found_at(&d, THING), [], "{name}");
        }
    }

    /// The game reports this when it draws the entity; we report it at load, in the link pass.
    #[test]
    fn a_material_with_a_custom_shader_stem_cannot_be_drawn_for_an_entity() {
        let file = materials(r#""my_mat": {"vertexShader": "shaders/my.vertex"}"#);
        let entity = thing("my_mat");
        let set = material_world(&file, &[(THING, &entity)]);
        // The index has the name: the reference resolves, to something an entity cannot use.
        let resolved = set
            .resource
            .materials()
            .resolve(
                bedrock_addon::families::material::MaterialGroupKind::Fancy,
                "my_mat",
            )
            .expect("my_mat");
        assert_eq!(resolved.vertex_shader_stem(), "my");
        let d = set.link();
        let found = found_at(&d, THING);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(
            (found[0].0, found[0].1),
            ("core/invalid_reference_worded", ERROR)
        );
        // Level 3 at draw time, the `Actor` variant drawn: a kept error.
        assert_eq!(kept_at(&d, THING), [true], "{d:#?}");
        assert_eq!(
            found[0].2,
            "Material shader \"shaders/my.vertex\" cannot be assigned to an entity"
        );
    }

    #[test]
    fn a_custom_material_that_inherits_a_vanilla_one_is_accepted() {
        // The supported way to make a custom material: a child of a vanilla material, in the
        // pack's copy of the vanilla file, so that it keeps the `entity` shader stem.
        let vanilla = material_fixture("vanilla/entity.material");
        let custom = r#""my_mat:entity_alphatest": {"+defines": ["USE_EMISSIVE"]}, "#;
        let file = vanilla.replacen(
            "\"version\": \"1.0.0\",",
            &format!("\"version\": \"1.0.0\", {custom}"),
            1,
        );
        assert_ne!(file, vanilla);
        let entity = thing("my_mat");
        let set = material_world(&file, &[(THING, &entity)]);
        let d = set.link();
        assert_eq!(found_at(&d, THING), []);
        assert_eq!(found_at(&d, MATERIAL_FILE), []);
    }

    const CONTROLLER_FILE: &str = "render_controllers/ghost.render_controllers.json";

    #[test]
    fn a_render_controller_a_pack_defines_resolves_in_both_forms_and_in_lower_case() {
        let controller = render_controller("controller.render.ghost", "");
        let found = ghost(
            r#""render_controllers": ["controller.render.ghost", "Controller.Render.Ghost", {"Controller.Render.Ghost": "query.is_baby"}]"#,
            &[(CONTROLLER_FILE, &controller)],
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_render_controller_nothing_defines_is_a_lint_note_at_its_index() {
        let controller = render_controller("controller.render.ghost", "");
        let more = [(CONTROLLER_FILE, controller.as_str())];
        let members = r#""render_controllers": ["controller.render.ghost", "Controller.Render.Nope", {"Controller.Render.Nope_Too": "1.0"}]"#;
        assert_eq!(
            ghost(members, &more),
            [
                says(
                    NOTE,
                    INFO,
                    &at("render_controllers/1"),
                    "render controller",
                    "controller.render.nope"
                ),
                // The object form: the member that names the controller, its key as written.
                says(
                    NOTE,
                    INFO,
                    &at("render_controllers/2/Controller.Render.Nope_Too"),
                    "render controller",
                    "controller.render.nope_too"
                ),
            ]
        );
        assert_eq!(
            ghost_with(members, &more, LoadOptions::default(), false),
            []
        );
    }

    #[test]
    fn a_render_controller_of_the_game_resolves_with_a_host_and_is_a_note_without_one() {
        let members = r#""render_controllers": ["controller.render.default"]"#;
        let host = hosted(&[("render controller", "controller.render.default")]);
        assert_eq!(ghost_with(members, &[], host, true), []);
        assert_eq!(
            ghost(members, &[]),
            [says(
                NOTE,
                INFO,
                &at("render_controllers/0"),
                "render controller",
                "controller.render.default"
            )]
        );
    }

    /// A controller whose key kept its capitals (an apostrophe before it stops the game's
    /// lower-casing) is registered under its folded name: a reference resolves, and nothing
    /// more is said than the load's own warning on the controller.
    #[test]
    fn a_controller_registered_under_a_folded_name_whose_key_kept_capitals_resolves() {
        const FILE: &str = "render_controllers/x.render_controllers.json";
        let text = "{\"format_version\": \"1.8.0\", \"render_controllers\": {\n// it's\n\"controller.render.Foo\": {\"geometry\": \"geometry.default\", \"textures\": [\"texture.default\"]}}}";
        let pig = entity_client(
            "minecraft:pig",
            r#""textures": {"default": "textures/entity/x"}, "geometry": {"default": "geometry.x"}, "render_controllers": ["controller.render.foo", "Controller.Render.Foo"]"#,
        );
        let found = super::super::super::common::link_with(
            &[],
            &[(FILE, text), ("entity/pig.entity.json", &pig)],
            LoadOptions::default(),
            LinkOptions::default(),
        );
        let about_controllers: Vec<Told> = told(&found, "rp 2", "entity/pig.entity.json")
            .into_iter()
            .filter(|said| said.3 == "render controller")
            .collect();
        assert_eq!(about_controllers, []);
        assert_eq!(told(&found, "rp 2", FILE), []);
    }

    #[test]
    fn a_render_controller_nothing_defines_in_either_form_is_a_note_and_its_entry_is_kept() {
        // The string form and the key of the object form, each looked up in lower case; a
        // controller nothing defines is kept, and the game logs nothing: a note.
        let text = entity_client(
            "demo:ghost",
            r#""render_controllers": ["Controller.Render.Ghost", "controller.render.nope", {"controller.render.ghost": "query.is_baby"}, {"Controller.Render.Nope_Too": "1.0"}]"#,
        );
        let controller = render_controller("controller.render.ghost", "");
        let behavior = entity("demo:ghost");
        let set = shipped_world(
            &[("entities/ghost.json", &behavior)],
            &[(GHOST, &text), (CONTROLLER_FILE, &controller)],
        );
        let d = linked_in(&set, GHOST);
        expect_at(&d, NOTE, INFO, &at("render_controllers/1"));
        expect_at(
            &d,
            NOTE,
            INFO,
            &at("render_controllers/3/Controller.Render.Nope_Too"),
        );
        assert_eq!(
            unresolved_names(&d),
            ["controller.render.nope", "controller.render.nope_too"],
            "{}",
            lines(&d).join("\n")
        );
        assert!(d.iter().all(|f| f.severity < WARNING));
        let entities = set.resource.entities_client();
        let ghost = entities
            .get(&bedrock_addon::id::EntityId::parse("demo:ghost"))
            .unwrap();
        assert_eq!(
            ghost
                .description
                .slots
                .render_controllers
                .as_ref()
                .unwrap()
                .len(),
            4
        );
    }

    #[test]
    fn a_finding_beside_an_empty_conditional_object_is_at_the_index_of_the_file() {
        let text = entity_client(
            "demo:ghost",
            r#""render_controllers": [{}, "controller.render.missing"]"#,
        );
        one_lazy_reference(
            &linked_ghost(&text, &[]),
            &at("render_controllers/1"),
            "controller.render.missing",
        );
        let text = entity_client(
            "demo:ghost",
            r#""render_controllers": ["controller.render.missing0", {}, {"controller.render.missing2": "1"}, {}, "controller.render.missing4"]"#,
        );
        let d = linked_ghost(&text, &[]);
        let paths: Vec<String> = d
            .iter()
            .filter(|f| f.code.id() == NOTE)
            .map(|f| f.location.json_path.to_string())
            .collect();
        assert_eq!(
            paths,
            [
                at("render_controllers/0"),
                at("render_controllers/2/controller.render.missing2"),
                at("render_controllers/4")
            ],
            "{}",
            lines(&d).join("\n")
        );
    }
}

#[cfg(feature = "attachable")]
mod attachable {
    use bedrock_addon::diagnostic::Kind;
    use bedrock_addon::id::AttachableId;
    use bedrock_addon::load::LoadOptions;
    use bedrock_addon::pack::LinkOptions;

    use super::super::super::common::game_link_with as link_with;
    use super::super::common::*;
    use attachable_at as at;

    #[test]
    fn a_material_resolves_in_lower_case_and_one_nothing_defines_is_a_kept_error() {
        let file = materials(ENTITY_MATERIAL);
        let text = attachable(
            "example:wand",
            r#""materials": {"default": "Entity_AlphaTest", "Other": "No_Such_Material"}"#,
        );
        let known = item("example:wand");
        let found = link_with(
            &[("items/wand.json", &known)],
            &[(WAND, &text), FANCY, ("materials/entity.material", &file)],
            LoadOptions::default(),
            LinkOptions {
                lints: false,
                ..Default::default()
            },
        );
        assert_eq!(
            told(&found, "rp 2", WAND),
            [says(
                WORDED,
                ERROR,
                &at("materials/Other"),
                "material",
                "no_such_material"
            )]
        );
        // The game's level-3 line, the file kept.
        assert!(
            found
                .iter()
                .filter(|finding| finding.code.id() == WORDED)
                .all(|finding| finding.kept),
            "{found:#?}"
        );
        assert_eq!(
            text_of(&found, WAND, WORDED),
            "Material \"no_such_material\" is referenced in file \"attachables/wand.json\" but not defined."
        );
    }

    #[test]
    fn a_material_whose_shader_is_no_actor_shader_is_an_invalid_reference() {
        let file = materials(r#""my_mat": {"vertexShader": "shaders/my.vertex"}"#);
        let text = attachable("example:wand", r#""materials": {"default": "my_mat"}"#);
        let known = item("example:wand");
        let found = link_with(
            &[("items/wand.json", &known)],
            &[(WAND, &text), FANCY, ("materials/entity.material", &file)],
            LoadOptions::default(),
            LinkOptions::default(),
        );
        assert_eq!(
            told(&found, "rp 2", WAND),
            // Level 3 at draw time, the `Actor` variant drawn: a kept error.
            [says(
                "core/invalid_reference_worded",
                ERROR,
                &at("materials/default"),
                "material",
                "my_mat"
            )]
        );
        assert!(
            found
                .iter()
                .filter(|finding| finding.code.id() == "core/invalid_reference_worded")
                .all(|finding| finding.kept),
            "{found:#?}"
        );
        assert_eq!(
            text_of(&found, WAND, "core/invalid_reference_worded"),
            "Material shader \"shaders/my.vertex\" cannot be assigned to an entity"
        );
    }

    #[test]
    fn a_material_nothing_defines_without_the_game_s_materials_is_noted() {
        let wand = attachable(
            "example:wand",
            r#""materials": {"default": "No_Such_Material"}"#,
        );
        let materials = r#"{"materials": {"version": "1.0.0", "entity_alphatest": {}}}"#;
        let files = [
            (WAND, wand.as_str()),
            // A `.material` file creates materials only when a list names it.
            FANCY,
            ("materials/entity.material", materials),
        ];
        let d = linked_in(&stack(&[pack(&files)]), WAND);
        // The lower-cased value, then the file (the client entity's text). The material list
        // is the add-on's own and no pack of the stack is the game's: the name may be the
        // game's, so the miss is an information; with the game's materials on the stack it is
        // the error of `a_material_resolves_in_lower_case_and_one_nothing_defines_is_a_kept_error`.
        expect(
            &d,
            WORDED,
            INFO,
            "Material \"no_such_material\" is referenced in file \"attachables/wand.json\" but not defined.",
        );
        expect_at(&d, WORDED, INFO, &at("materials/default"));
        assert_eq!(kinds_of(&d), ["material"]);
    }

    #[test]
    fn a_render_controller_resolves_in_lower_case_and_one_nothing_defines_is_a_lint_note() {
        let controller = render_controller("controller.render.wand", "");
        let members = r#""render_controllers": ["Controller.Render.Wand", {"Controller.Render.Nope": "1.0"}, "controller.render.nope_too"]"#;
        let more = [(
            "render_controllers/wand.render_controllers.json",
            controller.as_str(),
        )];
        assert_eq!(
            wand(members, &more),
            [
                says(
                    NOTE,
                    INFO,
                    &at("render_controllers/1/Controller.Render.Nope"),
                    "render controller",
                    "controller.render.nope"
                ),
                says(
                    NOTE,
                    INFO,
                    &at("render_controllers/2"),
                    "render controller",
                    "controller.render.nope_too"
                ),
            ]
        );
        assert_eq!(wand_with(members, &more, LoadOptions::default(), false), []);
    }

    #[test]
    fn a_render_controller_nothing_defines_in_either_form_is_a_note_and_its_entry_is_kept() {
        // The string form and the key of the object form, each looked up in lower case; a
        // controller nothing defines is kept, and the game logs nothing: a note.
        let controller = render_controller("controller.render.wand", "");
        let controller_file = (
            "render_controllers/wand.render_controllers.json",
            controller.as_str(),
        );
        let wand = attachable(
            "example:wand",
            r#""render_controllers": ["Controller.Render.Wand", "controller.render.nope", {"controller.render.wand": "query.is_baby"}, {"Controller.Render.Nope_Too": "1.0"}]"#,
        );
        let set = stack(&[pack(&[(WAND, wand.as_str()), controller_file])]);
        let d = linked_in(&set, WAND);
        expect_at(&d, NOTE, INFO, &at("render_controllers/1"));
        expect_at(
            &d,
            NOTE,
            INFO,
            &at("render_controllers/3/Controller.Render.Nope_Too"),
        );
        assert_eq!(
            unresolved_names(&d),
            ["controller.render.nope", "controller.render.nope_too"],
            "{}",
            lines(&d).join("\n")
        );
        assert_eq!(kinds_of(&d), ["render controller", "render controller"]);
        assert!(d.iter().all(|f| f.severity < WARNING));
        let attachables = set.resource.attachables();
        let own = attachables
            .get(&AttachableId::parse("example:wand"))
            .unwrap();
        assert_eq!(
            own.description
                .slots
                .render_controllers
                .as_ref()
                .unwrap()
                .len(),
            4
        );
        // One defined controller, named once: nothing is said.
        let wand = attachable(
            "example:wand",
            r#""render_controllers": ["controller.render.wand"]"#,
        );
        let d = linked_in(
            &stack(&[pack(&[(WAND, wand.as_str()), controller_file])]),
            WAND,
        );
        assert!(unresolved_names(&d).is_empty(), "{}", lines(&d).join("\n"));
        one_lazy_reference(
            &linked_in(&stack(&[pack(&[(WAND, wand.as_str())])]), WAND),
            &at("render_controllers/0"),
            "controller.render.wand",
        );
    }

    #[test]
    fn a_finding_beside_an_empty_conditional_object_is_at_the_index_of_the_file() {
        let wand = attachable(
            "example:wand",
            r#""render_controllers": [{}, "controller.render.missing"]"#,
        );
        one_lazy_reference(
            &linked_in(&stack(&[pack(&[(WAND, wand.as_str())])]), WAND),
            &at("render_controllers/1"),
            "controller.render.missing",
        );
        let wand = attachable(
            "example:wand",
            r#""render_controllers": ["controller.render.missing0", {}, {"controller.render.missing2": "1"}, {}, "controller.render.missing4"]"#,
        );
        let d = linked_in(&stack(&[pack(&[(WAND, wand.as_str())])]), WAND);
        let paths: Vec<String> = d
            .iter()
            .filter(|f| f.code.kind() == Kind::UnresolvedReference)
            .map(|f| f.location.json_path.to_string())
            .collect();
        assert_eq!(
            paths,
            [
                at("render_controllers/0"),
                at("render_controllers/2/controller.render.missing2"),
                at("render_controllers/4")
            ],
            "{}",
            lines(&d).join("\n")
        );
    }
}

#[cfg(feature = "entity_client_atomic")]
mod atomic {
    use bedrock_addon::diagnostic::Diagnostics;
    use bedrock_addon::load::LoadOptions;
    use bedrock_addon::pack::{LinkOptions, StackSet};

    use super::super::super::common::{hosted, link_with};
    use super::super::common::*;
    use atomic_at as at;

    const FILE: &str = "render_controllers/wisp.render_controllers.json";
    const UNSUPPORTED: &str = "core/atomic_unsupported_render_controller";
    const UNSUPPORTED_TEXT: &str = "Skipping an Atomic Entity - Unsupported render controller features (conditional enable, dynamic resources, multiple materials, or part visibility).";
    const FILTER_LIGHTING_TEXT: &str = "Atomic Entity - filter_lighting is not supported.";
    const LIGHT_EXPRESSION_TEXT: &str =
        "Atomic Entity - light_color_multiplier expressions are not supported.";

    /// A static controller member `name`, with `extra` members after its own.
    fn controller(name: &str, extra: &str) -> String {
        let comma = if extra.is_empty() { "" } else { ", " };
        format!(
            r#""{name}": {{"geometry": "Geometry.default", "materials": [{{"*": "Material.default"}}], "textures": ["Texture.default"]{comma}{extra}}}"#
        )
    }

    /// A render-controller file holding the controller members `controllers`.
    fn controllers(controllers: &[String]) -> String {
        format!(
            r#"{{"format_version": "1.8.0", "render_controllers": {{{}}}}}"#,
            controllers.join(", ")
        )
    }

    /// An atomic `demo:wisp` with a geometry that names the render controllers `names`.
    fn naming(names: &[&str]) -> String {
        let names: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();
        atomic(
            "demo:wisp",
            &format!(
                r#""geometry": {{"default": "geometry.wisp"}}, "render_controllers": [{}]"#,
                names.join(", ")
            ),
        )
    }

    /// The link findings about the atomic document of a pack with `wisp` and `controllers`.
    fn linked(wisp: &str, controllers: &str) -> Diagnostics {
        let files = [(WISP, wisp), (FILE, controllers)];
        linked_in(&stack(&[pack(&files)]), WISP)
    }

    /// The findings of [`wisp`] naming `controller.render.wisp` as [`FILE`] defines it.
    fn named(controller: &str) -> Vec<Told> {
        wisp(
            r#""render_controllers": ["controller.render.wisp"]"#,
            &[(FILE, controller)],
        )
    }

    #[test]
    fn a_material_is_looked_up_as_written_and_one_nothing_defines_is_a_lint_note() {
        let file = materials(ENTITY_MATERIAL);
        // Nothing is lower-cased for an atomic client entity: another case is another name.
        let members = r#""materials": {"default": "entity_alphatest", "upper": "Entity_AlphaTest", "other": "nope"}"#;
        let more = [FANCY, ("materials/entity.material", file.as_str())];
        assert_eq!(
            wisp(members, &more),
            [
                says(
                    NOTE,
                    INFO,
                    &at("materials/upper"),
                    "material",
                    "Entity_AlphaTest"
                ),
                says(NOTE, INFO, &at("materials/other"), "material", "nope"),
            ]
        );
        assert_eq!(wisp_with(members, &more, LoadOptions::default(), false), []);
        let host = hosted(&[("material", "Entity_AlphaTest"), ("material", "nope")]);
        assert_eq!(wisp_with(members, &more, host, true), []);
    }

    #[test]
    fn a_render_controller_nothing_defines_is_a_lint_note_and_no_feature_is_judged() {
        let members = r#""render_controllers": ["controller.render.nope"]"#;
        assert_eq!(
            wisp(members, &[]),
            [says(
                NOTE,
                INFO,
                &at("render_controllers/0"),
                "render controller",
                "controller.render.nope"
            )]
        );
        assert_eq!(wisp_with(members, &[], LoadOptions::default(), false), []);
        let host = hosted(&[("render controller", "controller.render.nope")]);
        assert_eq!(wisp_with(members, &[], host, true), []);
    }

    /// A pack whose atomic document names a defined controller and one no file defines.
    fn absent_controller_set() -> StackSet {
        let text = naming(&["controller.render.wisp", "controller.render.absent"]);
        let model = geometry("geometry.wisp");
        stack(&[pack(&[
            (WISP, text.as_str()),
            (
                FILE,
                &controllers(&[controller("controller.render.wisp", "")]),
            ),
            // The geometry `naming()` names: undefined, it would be a second note.
            ("models/entity/wisp.geo.json", model.as_str()),
        ])])
    }

    /// A controller no file defines is the cross-reference note a client entity gets for an
    /// unknown controller, at info; what the defined controller uses is the other tests'.
    #[cfg(feature = "geometry")]
    #[test]
    fn a_render_controller_nothing_defines_beside_a_defined_one_is_a_note() {
        let d = linked_in(&absent_controller_set(), WISP);
        one_note(&d, &at("render_controllers/1"), "controller.render.absent");
    }

    #[test]
    fn a_controller_of_plain_references_is_supported() {
        assert_eq!(named(&render_controller("controller.render.wisp", "")), []);
    }

    #[test]
    fn a_geometry_a_texture_or_a_material_that_is_no_plain_reference_is_unsupported() {
        for members in [
            r#""geometry": "query.is_baby ? Geometry.baby : Geometry.default", "textures": ["Texture.default"]"#,
            r#""geometry": "Geometry.default", "textures": ["query.is_baby ? Texture.baby : Texture.default"]"#,
            r#""geometry": "Geometry.default", "textures": ["Texture.default"], "materials": [{"*": "query.is_baby ? Material.baby : Material.default"}]"#,
        ] {
            let found = wisp_with(
                r#""render_controllers": ["controller.render.wisp"]"#,
                &[(
                    FILE,
                    &render_controller_of("controller.render.wisp", members),
                )],
                LoadOptions::default(),
                false,
            );
            assert_eq!(
                found,
                [says(
                    UNSUPPORTED,
                    WARNING,
                    &at("render_controllers/0"),
                    "",
                    ""
                )],
                "{members}"
            );
        }
    }

    #[test]
    fn a_render_controller_with_arrays_is_unsupported() {
        let dynamic = r#""controller.render.wisp": {"arrays": {"textures": {"Array.skins": ["Texture.default", "Texture.other"]}}, "geometry": "Geometry.default", "materials": [{"*": "Material.default"}], "textures": ["Array.skins[query.variant]"]}"#;
        let d = linked(
            &naming(&["controller.render.wisp"]),
            &controllers(&[dynamic.to_owned()]),
        );
        expect(&d, UNSUPPORTED, WARNING, UNSUPPORTED_TEXT);
        expect_at(&d, UNSUPPORTED, WARNING, &at("render_controllers/0"));
    }

    /// The game skips an unsupported controller for the entity: its lighting is not judged.
    #[test]
    fn an_unsupported_controller_is_told_once_and_its_lighting_is_not_judged() {
        let controller = render_controller(
            "controller.render.wisp",
            r#""part_visibility": [{"head": "query.is_baby"}], "filter_lighting": true, "light_color_multiplier": "query.is_baby ? 2.0 : 1.0""#,
        );
        let found = named(&controller);
        assert_eq!(
            found,
            [says(
                UNSUPPORTED,
                WARNING,
                &at("render_controllers/0"),
                "",
                ""
            )]
        );
    }

    #[test]
    fn of_two_controllers_the_unsupported_one_is_told_at_its_name() {
        let d = linked(
            &naming(&["controller.render.ok", "controller.render.arrays"]),
            &controllers(&[
                controller("controller.render.ok", ""),
                controller(
                    "controller.render.arrays",
                    r#""arrays": {"textures": {"Array.skins": ["Texture.default"]}}"#,
                ),
            ]),
        );
        let unsupported: Vec<_> = d
            .iter()
            .filter(|f| f.code.id() == UNSUPPORTED)
            .map(|f| (f.severity, f.location.json_path.to_string()))
            .collect();
        // At the second name of the document's list.
        assert_eq!(unsupported, [(WARNING, at("render_controllers/1"))]);
    }

    /// `false` leaves the flag clear.
    #[test]
    fn filter_lighting_false_says_nothing() {
        let d = linked(
            &naming(&["controller.render.wisp"]),
            &controllers(&[controller(
                "controller.render.wisp",
                r#""filter_lighting": false"#,
            )]),
        );
        none(&d, "core/atomic_filter_lighting_ignored");
    }

    #[test]
    fn a_constant_light_color_multiplier_says_nothing_as_a_number_or_a_string() {
        for value in ["2.0", "\"2.0\""] {
            let d = linked(
                &naming(&["controller.render.wisp"]),
                &controllers(&[controller(
                    "controller.render.wisp",
                    &format!(r#""light_color_multiplier": {value}"#),
                )]),
            );
            clean(&d);
        }
    }

    /// An expression that folds to a constant is a constant: with the compile check it is
    /// compiled and folded, so the entity is clean.
    #[cfg(feature = "molang")]
    #[test]
    fn a_light_color_multiplier_folding_to_a_constant_says_nothing() {
        let d = linked(
            &naming(&["controller.render.wisp"]),
            &controllers(&[controller(
                "controller.render.wisp",
                r#""light_color_multiplier": "1 + 1""#,
            )]),
        );
        clean(&d);
    }

    #[test]
    fn the_three_findings_carry_the_game_s_texts() {
        let text = atomic(
            "demo:wisp",
            r#""render_controllers": ["controller.render.a", "controller.render.b", "controller.render.c"]"#,
        );
        let controllers = r#"{"format_version": "1.8.0", "render_controllers": {
            "controller.render.a": {"geometry": "Geometry.default", "textures": ["Texture.default"], "part_visibility": [{"head": false}]},
            "controller.render.b": {"geometry": "Geometry.default", "textures": ["Texture.default"], "filter_lighting": true},
            "controller.render.c": {"geometry": "Geometry.default", "textures": ["Texture.default"], "light_color_multiplier": "query.is_baby ? 2.0 : 1.0"}}}"#;
        let found = link_with(
            &[],
            &[(WISP, &text), (FILE, controllers)],
            LoadOptions::default(),
            LinkOptions {
                lints: false,
                ..Default::default()
            },
        );
        assert_eq!(
            told(&found, "rp 2", WISP),
            [
                says(UNSUPPORTED, WARNING, &at("render_controllers/0"), "", ""),
                says(
                    "core/atomic_filter_lighting_ignored",
                    WARNING,
                    &at("render_controllers/1"),
                    "",
                    ""
                ),
                says(
                    "core/no_effect_worded",
                    WARNING,
                    &at("render_controllers/2"),
                    "",
                    ""
                ),
            ]
        );
        assert_eq!(text_of(&found, WISP, UNSUPPORTED), UNSUPPORTED_TEXT);
        assert_eq!(
            text_of(&found, WISP, "core/atomic_filter_lighting_ignored"),
            FILTER_LIGHTING_TEXT
        );
        assert_eq!(
            text_of(&found, WISP, "core/no_effect_worded"),
            LIGHT_EXPRESSION_TEXT
        );
    }
}
