//! `scripts`: the members of each version's shape and the effective scale of each axis.

use bedrock_addon_core::molang::Molang;
use bedrock_addon_shared_visual::Scripts;
use bedrock_addon_shared_visual::history;

use crate::common::*;

#[test]
fn the_newest_shape_reads_every_member() {
    let scripts: Scripts = parse(
        r#"{
            "variables": { "variable.attack_time": "public" },
            "initialize": ["variable.a = 1;", "variable.b = 2;"],
            "pre_animation": ["variable.c = query.is_baby;"],
            "scale": "0.9375",
            "parent_setup": "variable.helmet_layer_visible = 0.0;",
            "should_update_bones_and_effects_offscreen": "1.0",
            "should_update_effects_offscreen": "!query.is_on_screen",
            "hide_held_items": "variable.has_absorbed_tnt",
            "animate": ["walk", { "look_at_target": "query.is_baby" }]
        }"#,
    );
    assert_eq!(
        scripts.variables.as_ref().unwrap()["variable.attack_time"],
        "public"
    );
    assert_eq!(
        strings(scripts.initialize.as_ref()),
        ["variable.a = 1;", "variable.b = 2;"]
    );
    assert_eq!(
        strings(scripts.pre_animation.as_ref()),
        ["variable.c = query.is_baby;"]
    );
    assert_eq!(expression(scripts.scale.as_ref()), Some("0.9375"));
    assert_eq!(
        expression(scripts.parent_setup.as_ref()),
        Some("variable.helmet_layer_visible = 0.0;")
    );
    assert_eq!(
        expression(scripts.should_update_bones_and_effects_offscreen.as_ref()),
        Some("1.0")
    );
    assert_eq!(
        expression(scripts.should_update_effects_offscreen.as_ref()),
        Some("!query.is_on_screen")
    );
    assert_eq!(
        expression(scripts.hide_held_items.as_ref()),
        Some("variable.has_absorbed_tnt")
    );
    let animate = scripts.animate.as_ref().unwrap();
    assert_eq!(animate[0].name(), Some("walk"));
    assert_eq!(animate[1].name(), Some("look_at_target"));
}

#[test]
fn an_empty_scripts_object_has_no_members() {
    let scripts: Scripts = parse("{}");
    assert_eq!(scripts, Scripts::default());
}

/// `scaleX` and `scalex` are one script, and `scalex` wins wherever it is written; both are
/// kept as written.
#[test]
fn scalex_is_the_effective_x_scale_in_either_order() {
    for json in [
        r#"{ "scalex": "2.0", "scaleX": "3.0" }"#,
        r#"{ "scaleX": "3.0", "scalex": "2.0" }"#,
    ] {
        let scripts: Scripts = parse(json);
        assert_eq!(expression(scripts.scale_x.as_ref()), Some("3.0"));
        assert_eq!(expression(scripts.scalex.as_ref()), Some("2.0"));
        assert_eq!(
            scripts
                .effective_scale_x()
                .map(bedrock_addon_core::molang::MolangSource::as_str),
            Some("2.0")
        );
    }
}

#[test]
fn a_camel_case_scale_alone_is_the_effective_scale_of_its_axis() {
    let scripts: Scripts = parse(r#"{ "scaleY": "3.0" }"#);
    assert_eq!(
        scripts
            .effective_scale_y()
            .map(bedrock_addon_core::molang::MolangSource::as_str),
        Some("3.0")
    );
}

#[test]
fn an_axis_without_a_scale_member_has_no_effective_scale() {
    let scripts: Scripts = parse(r#"{ "scaleY": "3.0" }"#);
    assert!(scripts.effective_scale_z().is_none());
}

#[test]
fn a_number_builds_no_named_script() {
    let scripts: Scripts = parse(r#"{ "scalex": 0.9375, "scaleX": "2.0" }"#);
    assert!(matches!(scripts.scalex, Some(Molang::Const(_))));
    assert_eq!(
        scripts
            .effective_scale_x()
            .map(bedrock_addon_core::molang::MolangSource::as_str),
        Some("2.0"),
        "the number is skipped, so `scaleX` is the script"
    );
}

#[test]
#[expect(clippy::float_cmp, reason = "the reader gives exact values")]
fn the_1_10_0_script_list_elements_are_molang_values() {
    let scripts: history::v1_10_0::Scripts =
        parse(r#"{ "initialize": ["variable.a = 1;", 2, true], "animate": ["walk"] }"#);
    let initialize = scripts.initialize.unwrap();
    assert_eq!(expression(Some(&initialize[0])), Some("variable.a = 1;"));
    assert!(matches!(initialize[1], Molang::Const(c) if c == 2.0));
    assert!(matches!(initialize[2], Molang::Bool(true)));
}

#[test]
fn the_1_8_0_scripts_hold_the_scale_scripts_and_parent_setup() {
    let scripts: history::v1_8_0::Scripts = parse(
        r#"{ "pre_animation": ["variable.x = 1;"], "scaleX": "1.5", "parent_setup": "variable.y = 0;" }"#,
    );
    assert_eq!(expression(scripts.scale_x.as_ref()), Some("1.5"));
    assert_eq!(scripts.pre_animation.unwrap().len(), 1);
    assert!(scripts.parent_setup.is_some());
}
