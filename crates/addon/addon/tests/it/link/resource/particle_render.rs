//! A particle effect's material is a material of the resource stack.

use bedrock_addon::diagnostic::Diagnostic;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::particle::{
    BRP, FILE, MATERIALS, TEXTURE, all_said, at_effect, components, effect_at, info, linked,
    linked_with, placed,
};
use crate::link::common::{game_link_with as link_with, hosted};

/// The findings of an effect drawn with `material` (and the pack's texture).
fn drawn_with(material: &str, load: LoadOptions) -> Vec<Diagnostic> {
    let text = effect_at(
        "1.26.10",
        material,
        "textures/particle/mine",
        &components(""),
    );
    linked_with(&text, &[], load, LinkOptions::default())
}

#[test]
fn a_material_a_pack_defines_is_no_finding() {
    assert_eq!(all_said(&drawn_with("mine", LoadOptions::default())), []);
    // A variant is named `<material>.<variant>`.
    assert_eq!(
        all_said(&drawn_with("mine.glow", LoadOptions::default())),
        []
    );
}

#[test]
fn a_material_nothing_defines_is_an_unresolved_reference_information() {
    let found = drawn_with("no_such_material", LoadOptions::default());
    placed(&found);
    let path = format!("{BRP}/material");
    assert_eq!(
        all_said(&found),
        [info(
            "core/unresolved_reference",
            &path,
            "material",
            "no_such_material"
        )]
    );
    // Ours: the finding has no text of vanilla's.
    assert_eq!(found[0].code.to_string(), "unresolved reference");
}

#[test]
fn a_material_name_is_compared_as_written() {
    let path = format!("{BRP}/material");
    for name in ["Mine", "mine.dim", "mine "] {
        assert_eq!(
            all_said(&drawn_with(name, LoadOptions::default())),
            [info("core/unresolved_reference", &path, "material", name)],
            "{name}"
        );
    }
}

#[test]
fn a_material_of_the_game_resolves_with_a_host_that_has_it_and_not_without_one() {
    let path = format!("{BRP}/material");
    let missing = [info(
        "core/unresolved_reference",
        &path,
        "material",
        "particles_alpha",
    )];
    // Without a host the crate has no list of the game's materials.
    assert_eq!(
        all_said(&drawn_with("particles_alpha", LoadOptions::default())),
        missing
    );
    let host = hosted(&[("material", "particles_alpha")]);
    assert_eq!(all_said(&drawn_with("particles_alpha", host)), []);
    // A host is believed when it says no; the stack's own material still resolves.
    let other = hosted(&[("material", "particles_blend")]);
    assert_eq!(
        all_said(&drawn_with("particles_alpha", other.clone())),
        missing
    );
    assert_eq!(all_said(&drawn_with("mine", other)), []);
}

/// a kind is judged only where the stack or a host has a view of it. A stack
/// whose packs create no material and that has no host cannot tell a material of the
/// game from a missing one, and says nothing; one material source, or a host, and the
/// same name is told as the rule says.
#[test]
fn a_stack_without_a_material_source_and_without_a_host_judges_no_material() {
    let text = effect_at(
        "1.26.10",
        "no_such_material",
        "textures/particle/mine",
        &components(""),
    );
    let path = format!("{BRP}/material");
    let told = [info(
        "core/unresolved_reference",
        &path,
        "material",
        "no_such_material",
    )];
    let without = [(FILE, text.as_str()), TEXTURE];
    let linked = |files: &[(&'static str, &str)], load: LoadOptions| {
        at_effect(&link_with(&[], files, load, LinkOptions::default()))
    };
    // No source, no host: nothing is said of the kind.
    assert_eq!(all_said(&linked(&without, LoadOptions::default())), []);
    // One source: the stack has the kind and lacks the name.
    let with = [(FILE, text.as_str()), TEXTURE, MATERIALS[0], MATERIALS[1]];
    assert_eq!(all_said(&linked(&with, LoadOptions::default())), told);
    // A host answers for the kind: its no is believed.
    let host = hosted(&[("material", "particles_alpha")]);
    assert_eq!(all_said(&linked(&without, host)), told);
}

#[test]
fn a_legacy_effect_is_held_to_the_rule_at_the_same_member() {
    let text = effect_at("1.10.0", "nope", "textures/particle/mine", &components(""));
    let path = format!("{BRP}/material");
    assert_eq!(
        all_said(&linked(&text)),
        [info("core/unresolved_reference", &path, "material", "nope")]
    );
}

/// The presence half is the load's: a legacy effect without a material is told there
/// (`particle has no material!`), and the link pass adds nothing about the empty name.
#[test]
fn an_effect_without_a_material_is_the_loads_finding_alone() {
    let text = format!(
        r#"{{"format_version": "1.10.0", "particle_effect": {{"description": {{"identifier": "demo:a", "basic_render_parameters": {{"texture": "textures/particle/mine"}}}}, {}}}}}"#,
        components("")
    );
    assert_eq!(all_said(&linked(&text)), []);
}
