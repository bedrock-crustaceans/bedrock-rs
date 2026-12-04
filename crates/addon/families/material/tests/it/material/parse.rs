//! A material file read on its own: its three forms (wrapped, flat, a single material), the
//! keys, the root members that are no material, and the input that is refused.

use bedrock_addon_core::diagnostic::Severity::{Error, Info};
use bedrock_addon_family_material::{
    MaterialDef, MaterialFileForm, MaterialKey, StencilFace, StencilRefOverride,
};

use crate::common::{
    SINGLE_IN_A_WRAPPER, file, finding, fixture_text, found, keys, member_findings, parse_at,
    rendered, trailing, versioned, wrapped, x,
};

#[test]
fn a_wrapped_1_0_0_file_is_unwrapped() {
    let text = r#"{"materials": {"version": "1.0.0", "a": {"vertexShader": "s"}, "b:a": {}}}"#;
    let document = file(text);
    let MaterialFileForm::Wrapped { version } = &document.form else {
        panic!("not wrapped: {:?}", document.form);
    };
    assert_eq!(version.to_string(), "1.0.0");
    assert_eq!(keys(text), ["a", "b:a"]);
    // `version` is the wrapper's, no material.
    assert!(document.extra.is_empty());
    assert_eq!(found(text), []);
}

// The vanilla file is gdk-retail 1.26.45 `resource_packs/vanilla/materials/sky.material`,
// copied unchanged: the one vanilla file in the flat form.
#[test]
fn the_flat_vanilla_sky_file_is_read_as_the_material_map() {
    let text = fixture_text("vanilla/sky.material");
    let document = file(&text);
    assert_eq!(document.form, MaterialFileForm::Flat);
    assert_eq!(
        keys(&text),
        ["sun_moon", "stars", "cubemap", "skyplane", "end_sky"]
    );
    assert_eq!(found(&text), []);
    assert_eq!(
        document.materials[&MaterialKey::new("sun_moon")]
            .vertex_shader
            .as_deref(),
        Some("shaders/uv.vertex")
    );
}

#[test]
fn a_root_with_a_string_vertex_shader_is_one_material_named_after_the_file() {
    let text =
        r#"{"vertexShader": "shaders/entity.vertex", "fragmentShader": "shaders/entity.fragment"}"#;
    let document = parse_at("materials/foo.material", text).expect("loads");
    assert_eq!(
        document.form,
        MaterialFileForm::Single {
            stem: "foo".to_owned(),
            wrapper: None
        }
    );
    let key = MaterialKey::new("foo");
    assert_eq!(document.materials.len(), 1);
    let material = &document.materials[&key];
    assert_eq!(
        material.vertex_shader.as_deref(),
        Some("shaders/entity.vertex")
    );
    assert_eq!(
        material.fragment_shader.as_deref(),
        Some("shaders/entity.fragment")
    );
    assert_eq!(rendered(document.diagnostics().iter()), []);
    // The stem is the name without directory and extension.
    let nested = parse_at("materials/sub/bar.baz.material", text).expect("loads");
    assert_eq!(
        nested.form,
        MaterialFileForm::Single {
            stem: "bar.baz".to_owned(),
            wrapper: None
        }
    );
}

#[test]
fn a_vertex_shader_that_is_no_string_does_not_make_the_single_form() {
    // A string check on the value: an object under that name is a material called `vertexShader`.
    let text = r#"{"vertexShader": {"fragmentShader": "f"}}"#;
    let document = file(text);
    assert_eq!(document.form, MaterialFileForm::Flat);
    assert_eq!(keys(text), ["vertexShader"]);
}

#[test]
fn a_key_splits_at_its_last_colon_and_merges_on_its_first() {
    let key = MaterialKey::parse("a:b:c");
    assert_eq!(key.name, "a:b");
    assert_eq!(key.parent.as_deref(), Some("c"));
    assert!(!key.extend);
    assert_eq!(key.base_name(), "a");
    assert_eq!(key.to_string(), "a:b:c");
    let text = wrapped(r#""c": {}, "a:b:c": {}"#);
    let document = file(&text);
    assert!(document.materials.contains_key(&key));
}

#[test]
fn a_key_is_an_optional_plus_a_name_and_an_optional_colon_and_parent() {
    let plain = MaterialKey::parse("x");
    assert_eq!(plain, MaterialKey::new("x"));
    assert_eq!((plain.extend, plain.parent.clone()), (false, None));
    assert_eq!(plain.base_name(), "x");
    let extend = MaterialKey::parse("+x:p");
    assert!(extend.extend);
    assert_eq!(extend.name, "x");
    assert_eq!(extend.parent.as_deref(), Some("p"));
    // The merge compares the key as written, `+` included.
    assert_eq!(extend.base_name(), "+x");
    // Only one `+` is the prefix.
    assert_eq!(MaterialKey::parse("++x").name, "+x");
    assert_eq!(MaterialKey::parse("x:").parent.as_deref(), Some(""));
}

#[test]
fn a_key_is_written_back_as_it_was_written() {
    for text in [
        "x", "+x", "x:p", "+x:p", "a:b:c", "x:", ":p", "+", "", "++x",
    ] {
        assert_eq!(MaterialKey::parse(text).to_string(), text);
    }
}

#[test]
fn a_root_member_that_is_no_object_is_no_material() {
    // vanilla creates a material from any member (all defaults); ours keeps the member for
    // write-back, warns and creates none.
    let text = r#"{"a": {}, "format_version": "1.10.0", "n": 5, "l": []}"#;
    let document = file(text);
    assert_eq!(keys(text), ["a"]);
    assert_eq!(
        document
            .extra
            .iter()
            .map(|(key, _)| key)
            .collect::<Vec<_>>(),
        ["format_version", "n", "l"]
    );
    let wrong = |at: &str| finding("core/invalid_type", Info, at, "wrong JSON type");
    assert_eq!(
        found(text),
        [wrong("format_version"), wrong("n"), wrong("l")]
    );
}

#[test]
fn a_null_root_member_is_kept_and_says_nothing() {
    // The game's patching treats a null as "no change": a pack writes one to leave a material alone.
    let text = r#"{"a": null, "b": {}}"#;
    let document = file(text);
    assert_eq!(keys(text), ["b"]);
    assert!(document.extra.get("a").is_some());
    assert_eq!(found(text), []);
}

#[test]
fn a_file_that_is_no_json_is_rejected_with_the_client_s_text() {
    let rejected = parse_at("materials/x.material", r#"{"a": "#).expect_err("no JSON");
    let findings = rendered(rejected.diagnostics.iter());
    assert_eq!(findings.len(), 1);
    let (code, severity, at, text) = &findings[0];
    assert_eq!(
        (*code, *severity, at.as_str()),
        ("material/parse_error", Error, "")
    );
    assert!(
        text.starts_with("Error parsing materials/x.material :\n "),
        "{text}"
    );
    assert!(text.len() > "Error parsing materials/x.material :\n ".len());
}

#[test]
fn a_root_that_is_no_object_is_rejected() {
    for text in ["[]", "5", "\"x\"", "null"] {
        let rejected = parse_at("materials/x.material", text).expect_err("no object");
        assert_eq!(
            rendered(rejected.diagnostics.iter()),
            [finding("core/invalid_type", Error, "", "wrong JSON type")],
            "{text}"
        );
    }
}

#[test]
fn comments_a_bom_and_a_member_written_twice_are_read_as_the_client_reads_them() {
    let text = "\u{feff}{ // a comment\n \"a\": {\"vertexShader\": \"one\"}, /* b */ \"a\": {\"vertexShader\": \"two\"} }";
    let document = file(text);
    assert_eq!(document.materials.len(), 1);
    assert_eq!(
        document.materials[&MaterialKey::new("a")]
            .vertex_shader
            .as_deref(),
        Some("two")
    );
    assert_eq!(found(text), []);
}

#[test]
fn a_wrapped_file_whose_map_has_a_string_vertex_shader_is_a_single_material_too() {
    // The client looks for the `vertexShader` after it unwrapped the copy.
    let text = SINGLE_IN_A_WRAPPER;
    let document = parse_at("materials/foo.material", text).expect("loads");
    let MaterialFileForm::Single { stem, wrapper } = &document.form else {
        panic!("not single: {:?}", document.form);
    };
    assert_eq!(stem, "foo");
    assert_eq!(
        wrapper.as_ref().map(ToString::to_string).as_deref(),
        Some("1.0.0")
    );
    assert_eq!(
        document.materials[&MaterialKey::new("foo")]
            .vertex_shader
            .as_deref(),
        Some("s")
    );
}

#[test]
fn every_typed_member_is_read_into_its_field() {
    let text = versioned(
        r#""vertexShader": "v", "fragmentShader": "f", "geometryShader": "g",
           "depthFunc": "Always",
           "frontFace": {"stencilFunc": "Equal", "stencilFailOp": "Replace",
                         "stencilDepthFailOp": "Keep", "stencilPassOp": "Replace"},
           "backFace": {},
           "stencilRefOverride": false, "stencilRef": 300,
           "stencilReadMask": 4294967295, "stencilWriteMask": 0,
           "blendSrc": "One", "blendDst": "Zero", "alphaSrc": "DestAlpha", "alphaDst": "DestColor",
           "vertexFields": [{"field": "Position"}, {}, {"field": "UV0", "note": 1}],
           "depthBias": 100.0, "slopeScaledDepthBias": -0.5,
           "msaaSupport": "Both", "primitiveMode": "Line",
           "renderTargetFormats": [["R8_UNORM"], []],
           "isAnimatedTexture": true,
           "samplerStates": [{"samplerIndex": 2, "textureFilter": "Point", "textureWrap": "Repeat",
                              "shaderStage": "Vertex", "comparisonFunc": "Less", "note": 1}]"#,
    );
    assert_eq!(member_findings(&text), []);
    let read = x(&text);
    assert_eq!(read.vertex_shader.as_deref(), Some("v"));
    assert_eq!(read.fragment_shader.as_deref(), Some("f"));
    assert_eq!(read.geometry_shader.as_deref(), Some("g"));
    assert_eq!(read.depth_func.as_deref(), Some("Always"));
    let front = read.front_face.as_ref().unwrap();
    assert_eq!(front.stencil_func.as_deref(), Some("Equal"));
    assert_eq!(front.stencil_fail_op.as_deref(), Some("Replace"));
    assert_eq!(front.stencil_depth_fail_op.as_deref(), Some("Keep"));
    assert_eq!(front.stencil_pass_op.as_deref(), Some("Replace"));
    assert_eq!(read.back_face, Some(StencilFace::default()));
    assert_eq!(read.stencil_ref_override, Some(false.into()));
    assert_eq!(read.stencil_ref, Some(300));
    assert_eq!(read.stencil_read_mask, Some(u32::MAX));
    assert_eq!(read.stencil_write_mask, Some(0));
    assert_eq!(read.blend_src.as_deref(), Some("One"));
    assert_eq!(read.blend_dst.as_deref(), Some("Zero"));
    assert_eq!(read.alpha_src.as_deref(), Some("DestAlpha"));
    assert_eq!(read.alpha_dst.as_deref(), Some("DestColor"));
    let fields = read.vertex_fields.as_ref().unwrap();
    assert_eq!(fields[0].field.as_deref(), Some("Position"));
    assert_eq!(fields[1].field, None);
    assert!(fields[2].extra.get("note").is_some());
    assert_eq!(read.depth_bias, Some(100.0));
    assert_eq!(read.slope_scaled_depth_bias, Some(-0.5));
    assert_eq!(read.msaa_support.as_deref(), Some("Both"));
    assert_eq!(read.primitive_mode.as_deref(), Some("Line"));
    assert_eq!(
        read.render_target_formats,
        Some(vec![vec!["R8_UNORM".to_owned()], vec![]])
    );
    assert!(read.is_animated_texture.is_some());
    let sampler = &read.sampler_states.replace.as_ref().unwrap()[0];
    assert_eq!(sampler.sampler_index, Some(2));
    assert_eq!(sampler.texture_filter.as_deref(), Some("Point"));
    assert_eq!(sampler.texture_wrap.as_deref(), Some("Repeat"));
    assert_eq!(sampler.shader_stage.as_deref(), Some("Vertex"));
    assert_eq!(sampler.comparison_func.as_deref(), Some("Less"));
    assert!(sampler.extra.get("note").is_some());
    assert!(read.extra.is_empty());
}

#[test]
fn a_null_member_is_the_absent_member_and_is_kept() {
    let text = versioned(
        r#""vertexShader": null, "states": null, "frontFace": null, "stencilRef": null,
           "variants": null, "depthBias": null"#,
    );
    assert_eq!(member_findings(&text), []);
    let read = x(&text);
    assert_eq!(read.extra.iter().count(), 6);
    let expected = MaterialDef {
        extra: read.extra.clone(),
        ..MaterialDef::default()
    };
    assert_eq!(read, expected);
}

#[test]
fn a_member_named_extra_or_key_rules_is_an_unknown_member_like_any_other() {
    let text = versioned(r#""extra": 1, "key_rules": "Legacy", "version": "9.9.9""#);
    assert_eq!(member_findings(&text), []);
    let read = x(&text);
    assert_eq!(read.key_rules, None);
    assert_eq!(read.extra.iter().count(), 3);
}

#[test]
fn defines_are_free_strings() {
    let text = versioned(r#""defines": ["BLUR_STEPS 4", "", "anything at all"]"#);
    assert_eq!(member_findings(&text), []);
    assert_eq!(x(&text).defines.replace.unwrap().len(), 3);
}

#[test]
fn the_stencil_reference_override_takes_a_number_as_the_client_s_as_bool_does() {
    // Vanilla's own `ui.material` writes `"stencilRefOverride": 0`: the game's bool conversion reads a number
    // as "not zero". The value keeps what was written.
    let number = StencilRefOverride::Number;
    for (value, held, on) in [
        ("0", number(0.0), false),
        ("1", number(1.0), true),
        ("-1", number(-1.0), true),
        ("2.5", number(2.5), true),
        ("0.0", number(0.0), false),
        ("true", StencilRefOverride::Flag(true), true),
        ("false", StencilRefOverride::Flag(false), false),
    ] {
        let text = versioned(&format!(r#""stencilRefOverride": {value}"#));
        assert_eq!(member_findings(&text), [], "{value}");
        let read = x(&text).stencil_ref_override;
        assert_eq!(read, Some(held), "{value}");
        assert_eq!(read.map(StencilRefOverride::is_on), Some(on), "{value}");
    }
    for value in ["\"true\"", "[]", "{}"] {
        let text = versioned(&format!(r#""stencilRefOverride": {value}"#));
        assert_eq!(
            member_findings(&text),
            [finding(
                "core/invalid_type",
                Info,
                "x/stencilRefOverride",
                "wrong JSON type"
            )],
            "{value}"
        );
    }
}

#[test]
fn the_prefixed_states_keys_are_read_into_their_own_lists() {
    let read = x(&versioned(
        r#""+states": ["Blending"], "-states": ["Wireframe"]"#,
    ));
    assert_eq!(read.states.replace, None);
    assert_eq!(read.states.add, Some(vec!["Blending".to_owned()]));
    assert_eq!(read.states.sub, Some(vec!["Wireframe".to_owned()]));
}

#[test]
fn variants_are_read_in_order_with_their_bodies() {
    let ok = versioned(
        r#""variants": [{"skinning": {"+defines": ["USE_SKINNING"]}}, {"two": {}, "three": {}}],
           "+variants": [{"extra": {"vertexFields": [{"field": "UV0"}]}}]"#,
    );
    assert_eq!(member_findings(&ok), []);
    let read = x(&ok);
    let replace = read.variants.replace.as_ref().unwrap();
    assert_eq!(
        replace[0].0["skinning"].defines.add,
        Some(vec!["USE_SKINNING".to_owned()])
    );
    assert_eq!(replace[1].0.keys().collect::<Vec<_>>(), ["two", "three"]);
    let add = read.variants.add.as_ref().unwrap();
    assert_eq!(
        add[0].0["extra"].vertex_fields.as_ref().unwrap()[0]
            .field
            .as_deref(),
        Some("UV0")
    );
}

#[test]
fn the_largest_float_and_an_integer_are_read_as_a_bias_as_they_are() {
    let max = versioned(r#""depthBias": 3.4028234e38, "slopeScaledDepthBias": 7"#);
    assert_eq!(member_findings(&max), []);
    assert_eq!(x(&max).depth_bias, Some(f32::MAX));
    assert_eq!(x(&max).slope_scaled_depth_bias, Some(7.0));
}

#[test]
fn content_after_the_root_value_is_reported_and_the_file_loads() {
    // The client's reader stops at the end of the root value; ours says what it left unread,
    // once per file, with the span of that content.
    let text = r#"{"a": {"vertexShader": "s"}} {"b": {}}"#;
    let document = file(text);
    assert_eq!(keys(text), ["a"]);
    assert_eq!(rendered(document.diagnostics().iter()), [trailing("")]);
    let finding = document.diagnostics().iter().next().unwrap();
    let span = finding.location.span.expect("the content's place");
    assert_eq!(
        &text[span.offset as usize..][..span.len as usize],
        r#"{"b": {}}"#
    );
}

#[test]
fn white_space_and_comments_after_the_root_value_are_no_content() {
    assert_eq!(found("{\"a\": {}}  // done\n"), []);
}
