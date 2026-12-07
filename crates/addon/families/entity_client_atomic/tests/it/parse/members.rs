//! The root, the description and the scripts of an atomic client entity: what reads, and the
//! members, types and identifiers that are refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{Molang, MolangSource};
use bedrock_addon_family_entity_client_atomic::{
    AabbDimensions, AnimateEntry, ConditionalAnimateEntry, EntityClientAtomic,
};
use bedrock_addon_shared_visual::{ControllerUse, HasVisuals};

use crate::common::*;

/// A minimal document loads without a finding as the value built by hand: no member is
/// invented.
#[test]
fn a_minimal_document_loads_as_the_value_built_by_hand() {
    let document = loaded(atomic(&wisp("", ""), &cx()));
    silent(document.diagnostics());
    assert_eq!(document.value(), &EntityClientAtomic::new(id("demo:wisp")));
    let d = &document.description;
    assert!(d.materials.is_none() && d.textures.is_none() && d.geometry.is_none());
    assert!(d.animations.is_none() && d.render_controllers.is_none());
    assert_eq!((&d.particle_effects, &d.sound_effects), (&None, &None));
    assert_eq!(d.scripts, None);
    assert_eq!(document.components, None);
    assert_eq!(document.aabb_dimensions(), None);
}

#[test]
fn a_payload_under_another_key_is_refused() {
    let text = r#"{"format_version": "beta", "minecraft:client_entity": {"description": {"identifier": "demo:wisp"}}}"#;
    let d = rejected(atomic(text, &cx()));
    // The game builds its input with the key `minecraft:atomic_client_entity`, so the
    // document input refuses the other key.
    expect(
        &d,
        "core/payload_under_other_key",
        Severity::Error,
        "The payload key does not match the expected one. Expected: 'minecraft:atomic_client_entity'. Actual: 'minecraft:client_entity'.",
    );
}

/// Read directly, an empty file is not loaded, with the information alone.
#[test]
fn an_empty_text_is_not_loaded_with_a_note() {
    let d = rejected(atomic("", &cx()));
    assert_eq!(lines(&d), ["Info core/empty_document  empty document"]);
}

/// The game parses the text itself before the document reader sees it, and says so.
#[test]
fn a_text_that_is_no_json_is_refused() {
    let d = rejected(atomic(r#"{"format_version": "beta", "#, &cx()));
    expect_prefix(
        &d,
        "entity_client_atomic/failed_to_parse_json",
        Severity::Error,
        "Failed to parse atomic client entity JSON:\n",
    );
    assert!(find(&d, "core/document_json", Severity::Error).is_none());
}

/// Every member the full fixture holds is read.
#[test]
fn every_member_of_the_full_document_is_read() {
    let text = fixture("wisp_with_every_member.json");
    let document = loaded(atomic(&text, &cx()));
    silent(document.diagnostics());
    let d = &document.description;
    assert_eq!(d.identifier.as_str(), "demo:wisp");
    let visuals = document.visuals();
    assert_eq!(
        visuals.material("default").unwrap().as_str(),
        "entity_alphatest"
    );
    assert_eq!(
        visuals.texture("default").unwrap().as_str(),
        "textures/entity/wisp"
    );
    assert_eq!(
        visuals.geometry("default").unwrap().as_str(),
        "geometry.wisp"
    );
    assert_eq!(
        visuals.animation("idle").unwrap().as_str(),
        "animation.wisp.idle"
    );
    assert_eq!(
        d.particle_effects
            .as_ref()
            .map(indexmap::map::IndexMap::len),
        Some(0)
    );
    assert_eq!(
        d.sound_effects.as_ref().map(indexmap::map::IndexMap::len),
        Some(0)
    );
    let scripts = d.scripts.as_ref().unwrap();
    assert_eq!(scripts.initialize.as_deref(), Some(&[][..]));
    assert_eq!(
        scripts.animate.as_ref().unwrap()[0],
        AnimateEntry::Name("idle".to_owned())
    );
    assert_eq!(
        d.render_controllers.as_ref().unwrap()[0]
            .controller()
            .unwrap()
            .as_str(),
        "controller.render.wisp"
    );
    assert_eq!(
        document.aabb_dimensions(),
        Some(&AabbDimensions::new(0.5, 0.5))
    );
    assert_eq!(visuals.render_controllers.len(), 1);
    assert_eq!(visuals.geometry.unwrap().len(), 1);
}

/// The box vanilla builds: half the width to each side, from the ground up.
#[test]
fn the_box_is_half_the_width_to_each_side_from_the_ground_up() {
    let document = loaded(atomic(&fixture("wisp_with_every_member.json"), &cx()));
    let (min, max) = document.aabb_dimensions().unwrap().bounds();
    assert_eq!((min, max), ([-0.25, 0.0, -0.25], [0.25, 0.5, 0.25]));
}

#[test]
fn a_description_member_of_the_client_entity_is_unrecognized_here() {
    for member in [
        r#""min_engine_version": "1.26.0""#,
        r#""spawn_egg": {}"#,
        r#""queryable_geometry": "default""#,
        r#""enable_attachables": true"#,
        r#""hide_armor": true"#,
        r#""held_item_scale": 1.0"#,
        r#""particle_emitters": {}"#,
    ] {
        let d = rejected(atomic(&wisp(member, ""), &cx()));
        assert_eq!(d.len(), 1, "{member}: {}", lines(&d).join("\n"));
        let name = member.split('"').nth(1).unwrap();
        expect_at(
            &d,
            "core/unrecognized_field",
            Severity::Error,
            &format!("{DESCRIPTION}/{name}"),
        );
    }
}

#[test]
fn a_script_member_of_the_client_entity_is_unrecognized_here() {
    for member in [
        r#""variables": {"variable.x": "public"}"#,
        r#""scale": "1.0""#,
        r#""parent_setup": "1.0""#,
    ] {
        let d = rejected(atomic(
            &wisp(&format!(r#""scripts": {{{member}}}"#), ""),
            &cx(),
        ));
        let name = member.split('"').nth(1).unwrap();
        expect_at(
            &d,
            "core/unrecognized_field",
            Severity::Error,
            &format!("{DESCRIPTION}/scripts/{name}"),
        );
    }
}

#[test]
fn a_conditional_render_controller_is_a_wrong_type() {
    let members = r#""render_controllers": ["controller.render.ok", {"controller.render.wisp": "query.is_baby"}]"#;
    let d = rejected(atomic(&wisp(members, ""), &cx()));
    expect_at(
        &d,
        "core/invalid_type",
        Severity::Error,
        &format!("{DESCRIPTION}/render_controllers/1"),
    );
    assert_eq!(d.len(), 1);
}

/// `animate` entries in the order written: a name, or an object with a `condition`, a
/// `blend_weight`, both (the game uses the `blend_weight`) or neither.
#[test]
fn mixed_animate_entries_read_in_order() {
    let document = loaded(atomic(
        &fixture("wisp_with_conditional_animate.json"),
        &cx(),
    ));
    silent(document.diagnostics());
    let animate = document
        .description
        .scripts
        .as_ref()
        .and_then(|scripts| scripts.animate.as_deref())
        .unwrap();
    let expression = |text: &str| Some(Molang::Expr(MolangSource::string_without_context(text)));
    let conditional = |name: &str, blend_weight, condition| {
        AnimateEntry::Conditional(ConditionalAnimateEntry {
            name: name.to_owned(),
            blend_weight,
            condition,
        })
    };
    assert_eq!(
        animate,
        [
            AnimateEntry::Name("default_controller".to_owned()),
            conditional("idle_controller", None, expression("v.enabled")),
            conditional("numeric_controller", Some(Molang::Const(0.5)), None),
            conditional(
                "both_controller",
                expression("v.canonical"),
                expression("v.legacy")
            ),
            conditional("unconditional_controller", None, None),
        ]
    );
}

#[test]
fn a_versioned_blend_weight_keeps_its_version() {
    let members = r#""animations": {"idle": "animation.wisp.idle"}, "scripts": {"animate": [{"name": "idle", "blend_weight": {"expression": "v.enabled", "version": 1}}]}"#;
    let document = loaded(atomic(&wisp(members, ""), &cx()));
    let animate = document.description.scripts.as_ref().unwrap();
    let Some([AnimateEntry::Conditional(entry)]) = animate.animate.as_deref() else {
        panic!("{animate:?}");
    };
    assert_eq!(
        entry.blend_weight,
        Some(Molang::Expr(MolangSource::object("v.enabled", 1)))
    );
}

/// The entries the game refuses, each as the one `animate` entry: the 1.26.60 object form, a
/// missing or empty `name`, and a `blend_weight` that is an array or a bool.
#[test]
fn an_invalid_animate_entry_is_refused() {
    let at = |member: &str| format!("{DESCRIPTION}/scripts/animate/0/{member}");
    for (entry, code, member) in [
        (
            r#"{"idle_controller": "v.enabled"}"#,
            "core/missing_required_field",
            "name",
        ),
        (
            r#"{"blend_weight": 1}"#,
            "core/missing_required_field",
            "name",
        ),
        (
            r#"{"name": "", "blend_weight": 1}"#,
            "core/invalid_value",
            "name",
        ),
        (
            r#"{"name": "idle_controller", "blend_weight": []}"#,
            "core/invalid_type",
            "blend_weight",
        ),
        (
            r#"{"name": "idle_controller", "blend_weight": true}"#,
            "core/invalid_type",
            "blend_weight",
        ),
    ] {
        let members = format!(r#""scripts": {{"animate": [{entry}]}}"#);
        let d = rejected(atomic(&wisp(&members, ""), &cx()));
        expect_at(&d, code, Severity::Error, &at(member));
    }
}

/// Each wrong type is reported once, at the member or element that has it.
#[test]
fn a_wrong_json_type_is_reported_once_at_its_member() {
    const BOX: &str = "minecraft:atomic_client_entity/components/minecraft:aabb_dimensions";
    for (members, rest, at) in [
        (
            r#""materials": {"default": 3}"#,
            "",
            format!("{DESCRIPTION}/materials/default"),
        ),
        (
            r#""geometry": "geometry.wisp""#,
            "",
            format!("{DESCRIPTION}/geometry"),
        ),
        // An object where a string is declared: the finding is the value's, not a path
        // into it.
        (
            r#""textures": {"default": {"path": "textures/wisp"}}"#,
            "",
            format!("{DESCRIPTION}/textures/default"),
        ),
        (
            r#""scripts": {"initialize": [{"a": {"b": 1}}]}"#,
            "",
            format!("{DESCRIPTION}/scripts/initialize/0"),
        ),
        (
            r#""render_controllers": "controller.render.wisp""#,
            "",
            format!("{DESCRIPTION}/render_controllers"),
        ),
        (
            r#""scripts": {"initialize": "variable.x = 1;"}"#,
            "",
            format!("{DESCRIPTION}/scripts/initialize"),
        ),
        (
            r#""scripts": {"pre_animation": [1]}"#,
            "",
            format!("{DESCRIPTION}/scripts/pre_animation/0"),
        ),
        (
            r#""scripts": {"pre_animation": ["a", 1]}"#,
            "",
            format!("{DESCRIPTION}/scripts/pre_animation/1"),
        ),
        (
            "",
            r#""components": {"minecraft:aabb_dimensions": {"width": "1", "height": 1}}"#,
            format!("{BOX}/width"),
        ),
        (
            "",
            r#""components": {"minecraft:aabb_dimensions": {"width": 1, "height": true}}"#,
            format!("{BOX}/height"),
        ),
        (
            "",
            r#""components": []"#,
            "minecraft:atomic_client_entity/components".to_owned(),
        ),
    ] {
        let d = rejected(atomic(&wisp(members, rest), &cx()));
        expect_at(&d, "core/invalid_type", Severity::Error, &at);
        assert_eq!(d.len(), 1, "{members} {rest}: {}", lines(&d).join("\n"));
    }
    let d = rejected(atomic(
        &beta(r#"{"description": {"identifier": 5}}"#),
        &cx(),
    ));
    expect_at(
        &d,
        "core/invalid_type",
        Severity::Error,
        &format!("{DESCRIPTION}/identifier"),
    );
    assert_eq!(d.len(), 1, "{}", lines(&d).join("\n"));
}

/// A member written `null` is present and fails its type, the optional members of the
/// description and the companions included.
#[test]
fn a_null_member_is_a_wrong_type() {
    for (members, rest, at) in [
        (
            r#""materials": null"#,
            "",
            format!("{DESCRIPTION}/materials"),
        ),
        (
            r#""scripts": {"animate": null}"#,
            "",
            format!("{DESCRIPTION}/scripts/animate"),
        ),
        ("", r#""components": null"#, COMPONENTS.to_owned()),
        (
            "",
            r#""components": {"minecraft:companion_block_avoidance": {"backup_anchor_offsets": [], "require_hidden_before_fallback": null}}"#,
            format!(
                "{COMPONENTS}/minecraft:companion_block_avoidance/require_hidden_before_fallback"
            ),
        ),
        (
            "",
            r#""components": {"minecraft:companion_block_clipping": {"hide_delay_seconds": null}}"#,
            format!("{COMPONENTS}/minecraft:companion_block_clipping/hide_delay_seconds"),
        ),
    ] {
        let d = rejected(atomic(&wisp(members, rest), &cx()));
        expect_at(&d, "core/invalid_type", Severity::Error, &at);
    }
}

#[test]
fn a_description_without_an_identifier_is_refused() {
    let d = rejected(atomic(&beta(r#"{"description": {}}"#), &cx()));
    expect_at(
        &d,
        "core/missing_required_field",
        Severity::Error,
        &format!("{DESCRIPTION}/identifier"),
    );
}

#[test]
fn a_payload_without_a_description_is_refused() {
    let d = rejected(atomic(&beta("{}"), &cx()));
    expect_at(
        &d,
        "core/missing_required_field",
        Severity::Error,
        DESCRIPTION,
    );
}

/// The text of an identifier without a namespace.
const NAMESPACE: &str = "string must be prefixed with a namespace (eg. namespace:value)";

#[test]
fn an_identifier_without_a_namespace_is_refused() {
    let d = rejected(atomic(
        &beta(r#"{"description": {"identifier": "wisp"}}"#),
        &cx(),
    ));
    expect(
        &d,
        "entity_client_atomic/namespace_text",
        Severity::Error,
        NAMESPACE,
    );
    expect_at(
        &d,
        "entity_client_atomic/namespace_text",
        Severity::Error,
        &format!("{DESCRIPTION}/identifier"),
    );
}

#[test]
fn an_identifier_with_an_empty_side_of_its_colon_is_refused() {
    for bad in [":wisp", "demo:", ":", ""] {
        let text = beta(&format!(r#"{{"description": {{"identifier": "{bad}"}}}}"#));
        let d = rejected(atomic(&text, &cx()));
        expect(
            &d,
            "entity_client_atomic/namespace_text",
            Severity::Error,
            NAMESPACE,
        );
        expect_at(
            &d,
            "entity_client_atomic/namespace_text",
            Severity::Error,
            &format!("{DESCRIPTION}/identifier"),
        );
    }
}

#[test]
fn an_identifier_with_a_character_on_each_side_of_a_colon_loads() {
    for good in ["minecraft:wisp", "a:b:c", "a:b"] {
        let text = beta(&format!(r#"{{"description": {{"identifier": "{good}"}}}}"#));
        let document = loaded(atomic(&text, &cx()));
        assert_eq!(document.description.identifier.as_str(), good);
    }
}

#[test]
fn an_unknown_payload_member_is_refused() {
    let d = rejected(atomic(&wisp("", r#""events": {}"#), &cx()));
    expect_at(
        &d,
        "core/unrecognized_field",
        Severity::Error,
        "minecraft:atomic_client_entity/events",
    );
}

#[test]
fn a_partial_scripts_object_reads_only_its_members() {
    let document = loaded(atomic(&partial_scripts(), &cx()));
    let scripts = document.description.scripts.as_ref().unwrap();
    assert_eq!(scripts.initialize, None);
    assert_eq!(scripts.pre_animation, None);
    assert_eq!(scripts.animate.as_ref().unwrap().len(), 1);
}

/// No lower-casing.
#[test]
fn names_are_kept_as_written() {
    let members = r#""materials": {"Default": "Entity_AlphaTest"}, "render_controllers": ["Controller.Render.Wisp"]"#;
    let text = beta(&format!(
        r#"{{"description": {{"identifier": "Demo:Wisp", {members}}}}}"#
    ));
    let document = loaded(atomic(&text, &cx()));
    assert_eq!(document.description.identifier.as_str(), "Demo:Wisp");
    assert!(document.visuals().material("Default").is_some());
    assert!(matches!(
        &document.visuals().render_controllers[0],
        ControllerUse::Always(id) if id.as_str() == "Controller.Render.Wisp"
    ));
}
