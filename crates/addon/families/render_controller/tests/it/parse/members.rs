//! The members of a controller as they are read, and the defaults of the ones a file leaves
//! out. A resource pack at `min_engine_version` 1.21.100 unless the test says otherwise.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{Molang, MolangSource, RawVersion};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_render_controller::{
    BonePattern, RenderController, RenderControllerArrays,
};

use crate::common::{
    OK, TYPE_ERROR, clean, expect, expect_at, expect_prefix, expr, file, fixture, loaded, parse,
    rejected, rp, test_of, unchecked, with,
};

#[test]
fn the_vanilla_armor_stand_file_reads_every_member() {
    let text = fixture("armor_stand.render_controllers.json");
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    clean(document.diagnostics());
    let c = &document.render_controllers["controller.render.armor_stand"];
    assert_eq!(c.geometry.as_str(), "geometry.default");
    assert_eq!(
        c.materials,
        [(
            BonePattern("*".to_owned()),
            MolangSource::string("material.default", RawVersion(13))
        )]
    );
    assert_eq!(c.textures[0].as_str(), "texture.default");
    assert_eq!(c.part_visibility[0].0.as_str(), "baseplate");
    assert_eq!(expr(&c.part_visibility[0].1), "!query.is_in_ui");
    let overlay = c.overlay_color.as_ref().unwrap();
    assert_eq!(expr(overlay.r.as_ref().unwrap()), "this");
    assert_eq!(expr(overlay.a.as_ref().unwrap()), "0.0");
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 8, 0))
    );
}

#[test]
fn the_vanilla_bow_file_reads_its_frame_arrays() {
    let text = fixture("bow.render_controllers.json");
    let document = loaded(parse(&text, &rp(1, 21, 100)));
    clean(document.diagnostics());
    let bow = &document.render_controllers["controller.render.bow"];
    let arrays = bow.arrays.as_ref().unwrap();
    assert_eq!(arrays.textures["array.bow_texture_frames"].len(), 4);
    assert_eq!(arrays.geometries["array.bow_geo_frames"].len(), 4);
    assert!(arrays.materials.is_empty());
}

#[test]
fn the_controller_of_vanilla_s_unit_test_loads() {
    let document = loaded(parse(&with(""), &rp(1, 21, 100)));
    clean(document.diagnostics());
    assert_eq!(document.render_controllers.len(), 1);
    assert_eq!(test_of(&document).geometry.as_str(), "geometry.default");
}

#[test]
fn filter_lighting_false_is_not_allowed() {
    let d = rejected(parse(&with(r#""filter_lighting": false"#), &rp(1, 21, 100)));
    expect_at(
        &d,
        "core/value_not_allowed",
        Severity::Error,
        "Value 'false' not allowed",
        "render_controllers/controller.render.test/filter_lighting",
    );
}

#[test]
fn filter_lighting_true_is_read() {
    let document = loaded(parse(&with(r#""filter_lighting": true"#), &rp(1, 21, 100)));
    assert!(test_of(&document).filter_lighting());
}

#[test]
fn a_uv_anim_without_offset_or_scale_is_refused() {
    let d = rejected(parse(
        &with(r#""uv_anim": {"offset": [0, 0]}"#),
        &rp(1, 21, 100),
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child scale not found",
    );
    let d = rejected(parse(
        &with(r#""uv_anim": {"scale": [1, 1]}"#),
        &rp(1, 21, 100),
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child offset not found",
    );
}

#[test]
fn a_uv_anim_pair_of_other_than_two_elements_is_refused() {
    let d = rejected(parse(
        &with(r#""uv_anim": {"offset": [0, 0, 0], "scale": [1, 1]}"#),
        &rp(1, 21, 100),
    ));
    expect_at(
        &d,
        "core/array_too_large",
        Severity::Error,
        "Array too large (3 > 2)",
        "render_controllers/controller.render.test/uv_anim/offset",
    );
    let d = rejected(parse(
        &with(r#""uv_anim": {"offset": [0, 0], "scale": [1]}"#),
        &rp(1, 21, 100),
    ));
    expect_at(
        &d,
        "core/array_too_small",
        Severity::Error,
        "Array too small (1 < 2)",
        "render_controllers/controller.render.test/uv_anim/scale",
    );
}

#[test]
fn a_uv_anim_pair_is_read_as_two_expressions() {
    let document = loaded(parse(
        &with(r#""uv_anim": {"offset": [0, 0.5], "scale": [1, 2]}"#),
        &rp(1, 21, 100),
    ));
    let uv = test_of(&document).uv_anim();
    assert_eq!(uv.offset, [Molang::Const(0.0), Molang::Const(0.5)]);
    assert_eq!(uv.scale, [Molang::Const(1.0), Molang::Const(2.0)]);
}

/// The channels a written colour object leaves out are `this`, not the member's default.
#[test]
fn a_partial_color_leaves_its_other_channels_this() {
    let document = loaded(parse(&with(r#""color": {"r": 0.5}"#), &rp(1, 21, 100)));
    let controller = test_of(&document);
    let written = controller.color.as_ref().unwrap();
    assert_eq!(written.r, Some(Molang::Const(0.5)));
    assert_eq!((&written.g, &written.b, &written.a), (&None, &None, &None));
    let [r, g, b, a] = controller.color();
    assert_eq!(r, Molang::Const(0.5));
    for channel in [g, b, a] {
        let source = channel.source().unwrap();
        assert_eq!(source.as_str(), "this");
        assert_eq!(source.raw_version(), Some(RawVersion(13)));
    }
}

/// A written `on_fire_color` loses its built-in channels the way a partial `color` does.
#[test]
fn an_empty_on_fire_color_loses_its_built_in_channels() {
    let document = loaded(parse(&with(r#""on_fire_color": {}"#), &rp(1, 16, 0)));
    for channel in test_of(&document).on_fire_color() {
        let source = channel.source().unwrap();
        assert_eq!(source.as_str(), "this");
        assert_eq!(source.raw_version(), Some(RawVersion(0)));
    }
}

#[test]
fn a_controller_without_optional_members_reads_the_defaults() {
    let document = loaded(parse(&file(OK), &rp(1, 21, 100)));
    let controller = &document.render_controllers["controller.render.ok"];
    assert!(controller.materials.is_empty() && controller.part_visibility.is_empty());
    assert_eq!(
        (
            &controller.arrays,
            &controller.color,
            &controller.overlay_color,
            &controller.on_fire_color,
            &controller.is_hurt_color
        ),
        (&None, &None, &None, &None, &None)
    );
    assert_eq!(
        (
            &controller.uv_anim,
            &controller.light_color_multiplier,
            controller.ignore_lighting
        ),
        (&None, &None, None)
    );
    assert_eq!(
        (
            controller.filter_lighting,
            controller.rebuild_animation_matrices
        ),
        (None, None)
    );

    for channel in controller
        .color()
        .into_iter()
        .chain(controller.overlay_color())
    {
        let source = channel.source().unwrap();
        assert_eq!(source.as_str(), "this");
        assert_eq!(source.raw_version(), Some(RawVersion(13)));
    }
    let [r, g, b, a] = controller.on_fire_color();
    assert_eq!((r, b), (Molang::Const(0.8), Molang::Const(0.0)));
    assert_eq!(
        expr(&g),
        "math.lerp(0.3f, 0.15f, math.pow(math.sin((query.on_fire_time / 20.0f) * 360.0f), 2.0f))"
    );
    assert_eq!(
        expr(&a),
        "math.hermite_blend(math.clamp((query.is_on_fire ? query.on_fire_time : (((query.on_fire_time < 5.0f) ? (5.0f - query.on_fire_time) : 0.0f))) / 5.0f, 0.0f, 1.0f)) * 0.7"
    );
    assert_eq!(g.source().unwrap().raw_version(), Some(RawVersion(13)));
    assert_eq!(
        controller.is_hurt_color(),
        [1.0, 0.0, 0.0, 0.25].map(Molang::Const)
    );
    assert_eq!(controller.light_color_multiplier(), Molang::Const(1.0));
    assert!(
        !controller.ignore_lighting()
            && !controller.filter_lighting()
            && !controller.rebuild_animation_matrices()
    );
    let uv = controller.uv_anim();
    assert_eq!(uv.offset, [0.0, 0.0].map(Molang::Const));
    assert_eq!(uv.scale, [1.0, 1.0].map(Molang::Const));
}

#[test]
fn written_scalars_are_read_as_written() {
    let document = loaded(parse(
        &with(
            r#""ignore_lighting": false, "rebuild_animation_matrices": true, "light_color_multiplier": 0.5, "arrays": {}"#,
        ),
        &rp(1, 21, 100),
    ));
    let c = test_of(&document);
    assert_eq!(c.ignore_lighting, Some(false));
    assert!(!c.ignore_lighting());
    assert_eq!(c.rebuild_animation_matrices, Some(true));
    assert!(c.rebuild_animation_matrices());
    assert_eq!(c.light_color_multiplier(), Molang::Const(0.5));
    assert_eq!(c.arrays, Some(RenderControllerArrays::default()));
}

#[test]
fn part_visibility_reads_a_number_a_bool_and_an_expression() {
    let document = loaded(parse(
        &with(r#""part_visibility": [{"a": 1}, {"b": false}, {"c": "query.is_baby"}]"#),
        &rp(1, 21, 100),
    ));
    clean(document.diagnostics());
    let list = &test_of(&document).part_visibility;
    assert_eq!(list[0], (BonePattern("a".to_owned()), Molang::Const(1.0)));
    assert_eq!(list[1], (BonePattern("b".to_owned()), Molang::Bool(false)));
    assert_eq!(expr(&list[2].1), "query.is_baby");
}

#[test]
fn a_part_visibility_object_value_is_a_type_error() {
    let d = rejected(parse(
        &with(r#""part_visibility": [{"a": {}}]"#),
        &rp(1, 21, 100),
    ));
    expect_prefix(&d, "core/unknown_child_option", Severity::Error, TYPE_ERROR);
}

/// The materials of `c` as (pattern, text) pairs, in the order they are applied.
fn materials_of(c: &RenderController) -> Vec<(String, String)> {
    c.materials
        .iter()
        .map(|(p, s)| (p.as_str().to_owned(), s.as_str().to_owned()))
        .collect()
}

/// A file whose controller's `materials` member is `materials`.
pub fn with_materials(materials: &str) -> String {
    file(&format!(
        r#""controller.render.test": {{"geometry": "geometry.default", "textures": ["texture.default"], "materials": {materials}}}"#
    ))
}

/// Sorted keys inside one object: `*` first, so `saddle` is applied last and wins.
#[test]
fn materials_of_one_object_are_applied_in_sorted_key_order() {
    let together = loaded(parse(
        &with_materials(r#"[{"saddle": "Material.a", "*": "Material.b"}]"#),
        &rp(1, 21, 100),
    ));
    assert_eq!(
        materials_of(test_of(&together)),
        [
            ("*".to_owned(), "material.b".to_owned()),
            ("saddle".to_owned(), "material.a".to_owned())
        ]
    );
}

#[test]
fn materials_of_separate_objects_keep_the_file_s_order() {
    let apart = loaded(parse(
        &with_materials(r#"[{"saddle": "Material.a"}, {"*": "Material.b"}]"#),
        &rp(1, 21, 100),
    ));
    assert_eq!(
        materials_of(test_of(&apart)),
        [
            ("saddle".to_owned(), "material.a".to_owned()),
            ("*".to_owned(), "material.b".to_owned())
        ]
    );
}

#[test]
fn bone_patterns_become_the_game_s_regex() {
    assert_eq!(
        BonePattern("arm*.l".to_owned()).to_regex(),
        r"arm[a-zA-Z0-9_\.]*.l"
    );
    assert_eq!(BonePattern("head".to_owned()).to_regex(), "head");
}

#[test]
fn materials_bool_and_number_are_read_as_the_game_reads_them() {
    let document = loaded(parse(
        &with_materials(r#"[{"a": true}, {"b": 2}]"#),
        &unchecked(),
    ));
    let materials = &test_of(&document).materials;
    assert_eq!(materials[0].1.as_str(), "true");
    assert_eq!(materials[1].1.as_str(), "");
}
