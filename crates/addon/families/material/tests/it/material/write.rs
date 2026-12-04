//! Writing a material file and a list back: what was read is
//! written, nothing else, and what the loader would read differently is refused.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::version::SemVersion;
use bedrock_addon_family_material::{
    KeyRules, Listed, MaterialDef, MaterialFile, MaterialFileForm, MaterialKey, SamplerState,
    StencilFace, StencilRefOverride, Variant, VertexField,
};
use bedrock_addon_json::Number;
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_json::{EncodeError, Unrepresentable, Value};
use indexmap::IndexMap;

use crate::common::{
    Rewrites, Rng, SINGLE_IN_A_WRAPPER, assert_written_as_authored, canonical, file, fixture_text,
    flat, parse, parse_at, rendered, rewrites, wrapped,
};
use crate::generate::{MATERIAL_KEYS, Read, built, compared_with_the_input, document};

/// Reads `text`, writes it, reads the result and requires the same value, the same findings
/// and an identical second writing. Returns the written text.
#[track_caller]
fn round_trip_at(path: &str, text: &str) -> String {
    let first = parse_at(path, text).expect("loads");
    let written = first.to_json().expect("writes");
    let second = parse_at(path, &written).unwrap_or_else(|rejected| {
        panic!(
            "the written text is refused: {:#?}\n{written}",
            rejected.diagnostics
        )
    });
    assert_eq!(*first, *second, "{written}");
    // The same findings; the writer's member order may put them in another order.
    let sorted = |document: &bedrock_addon_core::document::Document<MaterialFile>| {
        let mut findings: Vec<String> = rendered(document.diagnostics().iter())
            .into_iter()
            .map(|finding| format!("{finding:?}"))
            .collect();
        findings.sort();
        findings
    };
    assert_eq!(sorted(&first), sorted(&second), "{written}");
    assert_eq!(second.to_json().expect("writes again"), written);
    written
}

#[track_caller]
fn round_trip(text: &str) -> String {
    round_trip_at("materials/test.material", text)
}

/// The path of the refusal of writing `file`.
#[track_caller]
fn refused(file: &MaterialFile) -> String {
    match file.to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => at.to_string(),
        other => panic!("not refused: {other:?}"),
    }
}

fn flat_file(materials: Vec<(&str, MaterialDef)>) -> MaterialFile {
    MaterialFile {
        form: MaterialFileForm::Flat,
        materials: materials
            .into_iter()
            .map(|(key, def)| (MaterialKey::parse(key), def))
            .collect(),
        extra: UnknownMembers::default(),
    }
}

fn wrapped_file(version: &str, materials: Vec<(&str, MaterialDef)>) -> MaterialFile {
    MaterialFile {
        form: MaterialFileForm::Wrapped {
            version: SemVersion::parse(version).expect("a version"),
        },
        ..flat_file(materials)
    }
}

// The vanilla files are gdk-retail 1.26.45 `resource_packs/{vanilla,chemistry}/materials/`,
// copied unchanged.
#[test]
fn the_vanilla_files_round_trip() {
    for name in [
        "vanilla/sky.material",
        "vanilla/entity.material",
        "vanilla/cameraFacingSprite.material",
        "vanilla/chemistry/entity.material",
    ] {
        // Written back as authored: the written text is the file's own JSON value.
        let text = fixture_text(name);
        assert_written_as_authored(&text, &round_trip(&text));
    }
}

#[test]
fn a_wrapped_file_is_written_in_its_wrapper_with_the_version_first() {
    let written = round_trip(&wrapped(r#""b": {}, "a:b": {"vertexShader": "s"}"#));
    assert_eq!(
        written,
        "{\n  \"materials\": {\n    \"version\": \"1.0.0\",\n    \"b\": {},\n    \"a:b\": {\n      \"vertexShader\": \"s\"\n    }\n  }\n}\n"
    );
    // The version as written, build metadata included.
    let build = round_trip(r#"{"materials": {"version": "1.0.0+build.7", "a": {}}}"#);
    assert!(build.contains("\"version\": \"1.0.0+build.7\""), "{build}");
    // A wrapper with no material keeps its version.
    let empty = round_trip(r#"{"materials": {"version": "1.0.0"}}"#);
    assert!(empty.contains("\"version\": \"1.0.0\""), "{empty}");
}

#[test]
fn a_flat_file_and_a_single_material_are_written_without_a_wrapper() {
    assert_eq!(
        round_trip(&flat(r#""+x:p": {"defines": ["A"]}"#)),
        "{\n  \"+x:p\": {\n    \"defines\": [\n      \"A\"\n    ]\n  }\n}\n"
    );
    assert_eq!(round_trip("{}"), "{}\n");
    let single = round_trip_at(
        "materials/foo.material",
        r#"{"vertexShader": "shaders/entity.vertex", "custom": 1}"#,
    );
    assert_eq!(
        single,
        "{\n  \"vertexShader\": \"shaders/entity.vertex\",\n  \"custom\": 1\n}\n"
    );
}

#[test]
fn every_member_is_written_back_and_none_is_invented() {
    let members = r#""states": ["Blending"], "+states": ["Wireframe"], "-states": ["DisableCulling"],
        "defines": ["A"], "+defines": ["B 4"], "-defines": [],
        "samplerStates": [{"samplerIndex": 0, "textureFilter": "PCF", "textureWrap": "Clamp",
                           "shaderStage": "Pixel", "comparisonFunc": "Less", "note": 1}, {}],
        "+samplerStates": [], "-samplerStates": [{"samplerIndex": 9}],
        "vertexShader": "v", "fragmentShader": "f", "geometryShader": "g",
        "depthFunc": "Less",
        "frontFace": {"stencilFunc": "Always", "stencilFailOp": "Keep",
                      "stencilDepthFailOp": "Replace", "stencilPassOp": "Keep", "stencilPass": "Keep"},
        "backFace": {},
        "stencilRefOverride": true, "stencilRef": 300, "stencilReadMask": 0,
        "stencilWriteMask": 4294967295,
        "blendSrc": "One", "blendDst": "Zero", "alphaSrc": "One", "alphaDst": "Zero",
        "vertexFields": [{"field": "UV0"}, {}, {"field": "Color", "note": null}],
        "depthBias": 1.5, "slopeScaledDepthBias": -3,
        "msaaSupport": "MSAA", "primitiveMode": "Line",
        "renderTargetFormats": [["R8_UNORM", "nope"], []],
        "isAnimatedTexture": false,
        "variants": [{"skinning": {"+defines": ["USE_SKINNING"]}}, {}, {"a": {}, "a.b": {"variants": []}}],
        "+variants": [], "-variants": [{"gone": {"blendSrc": "Nope"}}],
        "vrGeometryShader": "x", "+vertexShader": "y", "varient": [], "depthFunc2": null,
        "stencilRefOverride2": {"deep": [1, 2.5, "x", true, null]}"#;
    for text in [
        wrapped(&format!(r#""x": {{{members}}}"#)),
        flat(&format!(r#""x": {{{members}}}"#)),
    ] {
        let written = round_trip(&text);
        // A whole float is written as the integer it reads back from.
        assert!(
            written.contains("\"slopeScaledDepthBias\": -3,"),
            "{written}"
        );
        // Member for member what was read: the same JSON value, order aside.
        let read = canonical;
        assert_eq!(read(&written), read(&text));
    }
}

#[test]
fn a_member_the_reader_does_not_take_is_written_back_as_it_was() {
    // Wrong types, nulls, values out of range, a mis-versioned wrapper, root members that are
    // no material: each is kept where it was read from.
    for text in [
        flat(
            r#""x": {"vertexShader": 5, "states": "Blending", "stencilRef": -1,
                    "depthBias": "1", "frontFace": [], "variants": {"a": {}},
                    "renderTargetFormats": "R8_UNORM", "isAnimatedTexture": null}"#,
        ),
        r#"{"materials": {"version": "2.0.0", "a": {"vertexShader": "s"}}}"#.to_owned(),
        r#"{"materials": {"version": "1.0.0", "a": {}}, "other": {"+defines": ["A"]}}"#.to_owned(),
        r#"{"a": {}, "format_version": "1.10.0", "n": 5, "nothing": null}"#.to_owned(),
    ] {
        let written = round_trip(&text);
        let read = canonical;
        assert_eq!(read(&written), read(&text));
    }
}

#[test]
fn what_the_reader_drops_is_not_written_back() {
    // Entries the reader drops with a warning are gone from the value, and stay gone.
    let text = flat(
        r#""x": {"states": ["Blending", 5], "samplerStates": [7, {"samplerIndex": 0}],
                "vertexFields": ["UV0"], "renderTargetFormats": ["R8_UNORM", ["R8_UNORM", 1]],
                "variants": [3, {"a": 1, "b": {}}]}"#,
    );
    let first = file(&text);
    let written = first.to_json().expect("writes");
    let second = file(&written);
    assert_eq!(*first, *second);
    assert_eq!(rendered(second.diagnostics().iter()), []);
    let read = canonical;
    assert_eq!(
        read(&written),
        read(
            r#"{"x": {"states": ["Blending"], "samplerStates": [{"samplerIndex": 0}],
                     "vertexFields": [], "renderTargetFormats": [["R8_UNORM"]],
                     "variants": [{"b": {}}]}}"#
        )
    );
}

#[test]
fn a_clamped_bias_is_written_as_the_float_it_was_read_as() {
    let first = file(&flat(
        r#""x": {"depthBias": 1e39, "slopeScaledDepthBias": -1e999}"#,
    ));
    let written = first.to_json().expect("writes");
    let second = file(&written);
    assert_eq!(*first, *second);
    assert_eq!(rendered(second.diagnostics().iter()), []);
}

/// What reading `text` on its own finds, as code and path.
fn found_at(text: &str) -> Vec<(&'static str, String)> {
    let found = crate::common::found(text);
    found.into_iter().map(|f| (f.0, f.2)).collect()
}

/// The material `x` of `text` with what `text` is written as.
#[track_caller]
fn x_and_written(text: &str) -> (MaterialDef, String) {
    let first = file(text);
    let written = first.to_json().expect("writes");
    assert_eq!(*first, *file(&written), "{written}");
    (first.materials[&MaterialKey::new("x")].clone(), written)
}

#[test]
fn the_key_rules_of_the_merge_are_not_written() {
    let mut value = flat_file(vec![("x", MaterialDef::default())]);
    value.materials[0].key_rules = Some(KeyRules::Versioned);
    assert_eq!(value.to_json().unwrap(), "{\n  \"x\": {}\n}\n");
    // The rules of a file read on its own are its form's.
    assert_eq!(
        value.key_rules(&MaterialKey::new("x")),
        Some(KeyRules::Versioned)
    );
    assert_eq!(
        file(&value.to_json().unwrap()).key_rules(&MaterialKey::new("x")),
        Some(KeyRules::Legacy)
    );
}

#[test]
fn a_wrapper_version_the_client_would_not_unwrap_is_refused() {
    for version in ["1.0.1", "2.0.0", "0.0.0", "1.0.0-beta"] {
        let value = wrapped_file(version, vec![("a", MaterialDef::default())]);
        assert_eq!(refused(&value), "materials/version", "{version}");
    }
    let mut any = wrapped_file("1.0.0", vec![]);
    any.form = MaterialFileForm::Wrapped {
        version: SemVersion::ANY,
    };
    assert_eq!(refused(&any), "materials/version");
    // 1.0.0 with build metadata passes the gate and is written.
    let build = wrapped_file("1.0.0+b", vec![("a", MaterialDef::default())]);
    assert!(build.to_json().is_ok());
}

#[test]
fn a_key_that_would_read_back_as_another_is_refused() {
    let odd = |key: MaterialKey| MaterialFile {
        form: MaterialFileForm::Flat,
        materials: IndexMap::from([(key, MaterialDef::default())]),
        extra: UnknownMembers::default(),
    };
    // A parent with a colon splits at another place on the way back.
    let parent = odd(MaterialKey {
        extend: false,
        name: "a".to_owned(),
        parent: Some("b:c".to_owned()),
    });
    assert_eq!(refused(&parent), "a:b:c");
    // A name with a colon and no parent reads back with one.
    assert_eq!(refused(&odd(MaterialKey::new("a:b"))), "a:b");
    // The wrapper's own members.
    let version = wrapped_file("1.0.0", vec![("version", MaterialDef::default())]);
    assert_eq!(refused(&version), "materials/version");
    let materials = flat_file(vec![("materials", MaterialDef::default())]);
    assert_eq!(refused(&materials), "materials");
    // In a wrapper it is a name like any other.
    let inside = wrapped_file("1.0.0", vec![("materials", MaterialDef::default())]);
    assert!(inside.to_json().is_ok());
}

#[test]
fn a_value_the_loader_refuses_or_reads_differently_is_refused() {
    let with = |def: MaterialDef| flat_file(vec![("x", def)]);
    // An unknown keyword is an error of the loader.
    let keyword = with(MaterialDef {
        blend_src: Some("Nope".to_owned()),
        ..MaterialDef::default()
    });
    assert_eq!(refused(&keyword), "x/blendSrc");
    // A known member hidden in `extra` would be read into its field.
    let mut hidden = MaterialDef::default();
    hidden
        .extra
        .insert("vertexShader".to_owned(), Value::from("s"));
    assert_eq!(refused(&with(hidden)), "x");
    // A null `isAnimatedTexture` reads back as the absent member.
    let null = with(MaterialDef {
        is_animated_texture: Some(Value::NULL),
        ..MaterialDef::default()
    });
    assert_eq!(refused(&null), "x");
    // A root member of `extra` that is an object would be a material.
    let mut object = flat_file(vec![]);
    object.extra.insert(
        "y".to_owned(),
        bedrock_addon_json::from_str_jsonc("{}").unwrap(),
    );
    assert_eq!(refused(&object), "");
    // Key rules on a variant body: nothing writes them, nothing reads them back.
    let body = MaterialDef {
        key_rules: Some(KeyRules::Legacy),
        ..MaterialDef::default()
    };
    let variant = with(MaterialDef {
        variants: Listed {
            replace: Some(vec![Variant(IndexMap::from([("v".to_owned(), body)]))]),
            ..Listed::default()
        },
        ..MaterialDef::default()
    });
    assert_eq!(refused(&variant), "x");
}

#[test]
fn a_bias_that_is_no_finite_number_is_refused_with_its_path() {
    for (bias, what) in [
        (f32::NAN, Unrepresentable::NaN),
        (f32::INFINITY, Unrepresentable::Infinity),
        (f32::NEG_INFINITY, Unrepresentable::NegativeInfinity),
    ] {
        let depth = flat_file(vec![(
            "x",
            MaterialDef {
                depth_bias: Some(bias),
                ..MaterialDef::default()
            },
        )]);
        match depth.to_json() {
            Err(EncodeError::NotRepresentable { at, what: found }) => {
                assert_eq!(at.to_string(), "x/depthBias");
                assert_eq!(found, what);
            }
            other => panic!("not refused: {other:?}"),
        }
        let slope = wrapped_file(
            "1.0.0",
            vec![(
                "x",
                MaterialDef {
                    slope_scaled_depth_bias: Some(bias),
                    ..MaterialDef::default()
                },
            )],
        );
        assert_eq!(refused(&slope), "materials/x/slopeScaledDepthBias");
    }
    // The largest finite floats are written and read back.
    let finite = flat_file(vec![(
        "x",
        MaterialDef {
            depth_bias: Some(f32::MAX),
            slope_scaled_depth_bias: Some(f32::MIN),
            ..MaterialDef::default()
        },
    )]);
    assert_eq!(*file(&finite.to_json().unwrap()), finite);
}

#[test]
fn the_single_form_is_written_only_as_one_parentless_material_with_a_vertex_shader() {
    let single = |materials: Vec<(&str, MaterialDef)>| MaterialFile {
        form: MaterialFileForm::Single {
            stem: "foo".to_owned(),
            wrapper: None,
        },
        ..flat_file(materials)
    };
    let shader = || MaterialDef {
        vertex_shader: Some("s".to_owned()),
        ..MaterialDef::default()
    };
    let good = single(vec![("foo", shader())]);
    let written = good.to_json().expect("writes");
    assert_eq!(*parse_at("materials/foo.material", &written).unwrap(), good);
    // No material, two, a parent, another name, or no vertex shader: no single form.
    assert_eq!(refused(&single(vec![])), "");
    assert_eq!(
        refused(&single(vec![("foo", shader()), ("b", shader())])),
        ""
    );
    assert_eq!(refused(&single(vec![("foo:p", shader())])), "");
    assert_eq!(refused(&single(vec![("+foo", shader())])), "");
    assert_eq!(refused(&single(vec![("bar", shader())])), "");
    assert_eq!(
        refused(&single(vec![("foo", MaterialDef::default())])),
        "vertexShader"
    );
}

#[test]
fn a_built_value_with_every_member_reads_back_equal() {
    let strings = |names: &[&str]| Some(names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>());
    let def = MaterialDef {
        states: Listed {
            add: strings(&["Blending"]),
            sub: strings(&["Wireframe"]),
            ..Listed::default()
        },
        defines: Listed {
            replace: strings(&["A", "B 2"]),
            ..Listed::default()
        },
        sampler_states: Listed {
            add: Some(vec![SamplerState {
                sampler_index: Some(7),
                texture_filter: Some("Bilinear".to_owned()),
                ..SamplerState::default()
            }]),
            ..Listed::default()
        },
        vertex_shader: Some("shaders/entity.vertex".to_owned()),
        front_face: Some(StencilFace {
            stencil_func: Some("Equal".to_owned()),
            ..StencilFace::default()
        }),
        stencil_ref: Some(300),
        vertex_fields: Some(vec![
            VertexField {
                field: Some("Position".to_owned()),
                ..VertexField::default()
            },
            VertexField::default(),
        ]),
        depth_bias: Some(0.25),
        render_target_formats: Some(vec![vec!["R8_UNORM".to_owned()]]),
        is_animated_texture: Some(Value::from(true)),
        variants: Listed {
            add: Some(vec![Variant(IndexMap::from([(
                "skinning".to_owned(),
                MaterialDef {
                    defines: Listed {
                        add: strings(&["USE_SKINNING"]),
                        ..Listed::default()
                    },
                    ..MaterialDef::default()
                },
            )]))]),
            ..Listed::default()
        },
        ..MaterialDef::default()
    };
    let value = wrapped_file(
        "1.0.0",
        vec![("base", MaterialDef::default()), ("x:base", def)],
    );
    let written = value.to_json().expect("writes");
    let read = file(&written);
    assert_eq!(*read, value);
    assert_eq!(rendered(read.diagnostics().iter()), []);
}

/// A file whose one material nests `levels` variant bodies.
fn nested(levels: usize) -> MaterialFile {
    let mut def = MaterialDef::default();
    for _ in 0..levels {
        def = MaterialDef {
            variants: Listed {
                replace: Some(vec![Variant(IndexMap::from([("v".to_owned(), def)]))]),
                ..Listed::default()
            },
            ..MaterialDef::default()
        };
    }
    flat_file(vec![("x", def)])
}

#[test]
fn variants_nested_as_deep_as_the_loader_reads_are_written_and_deeper_ones_refused() {
    // The loader reads 128 levels of JSON: the root, the material, and three per variant body.
    let deepest = (0..60)
        .rev()
        .find(|levels| nested(*levels).to_json().is_ok())
        .expect("some depth is written");
    assert_eq!(deepest, 42);
    let written = nested(deepest).to_json().unwrap();
    assert_eq!(*file(&written), nested(deepest));
    assert!(matches!(
        nested(deepest + 1).to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
    // And the loader agrees about the next one.
    let too_deep = format!(
        "{{\"x\": {}{{}}{}}}",
        "{\"variants\": [{\"v\": ".repeat(deepest + 1),
        "}]}".repeat(deepest + 1)
    );
    assert!(parse(&too_deep).is_err());
}

#[test]
fn a_value_nested_two_hundred_thousand_deep_is_refused_and_dropped_without_recursion() {
    // Built by a caller, never read: neither the writer nor `Drop` may recurse through it.
    let deep = nested(200_000);
    assert!(matches!(
        deep.to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
    drop(deep);
}

#[test]
fn the_comparison_with_the_input_sees_each_kind_of_difference() {
    // The oracle of the as-authored checks, on differences written by hand.
    let none = |input: &str, written: &str| rewrites(input, written).map(|found| found.is_none());
    assert_eq!(
        none(
            r#"{"a": 1, "b": [1.0, "x", null, true]}"#,
            r#"{"b": [1, "x", null, true], "a": 1.0}"#
        ),
        Ok(true)
    );
    assert_eq!(none("// c\n{\"a\": 1, \"a\": 2}", r#"{"a": 2}"#), Ok(true));
    let found = rewrites(
        r#"{"a": [1, "x", 2], "v": [{"k": 5, "m": {}}], "n": 1e999, "f": 4294967295}"#,
        r#"{"a": ["x"], "v": [{"m": {}}], "n": 1.7976931348623157e308, "f": 4294967296}"#,
    )
    .unwrap();
    assert_eq!((found.dropped, found.clamped, found.rounded), (3, 1, 1));
    for (input, written) in [
        (r#"{"a": 0}"#, r#"{"a": false}"#),
        (r#"{"a": 1}"#, r#"{"a": 2}"#),
        (r#"{"a": 1}"#, r#"{"a": 1, "b": 2}"#),
        (r#"{"a": {"k": 1}}"#, r"{}"),
        (r#"{"a": "x"}"#, r#"{"a": "y"}"#),
        (r"[1, 2]", r"[2, 1]"),
        (r"[1]", r"[1, 1]"),
        (r#"{"a": null}"#, r#"{"a": false}"#),
    ] {
        assert!(rewrites(input, written).is_err(), "{input} {written}");
    }
}

#[test]
fn a_bias_no_float_holds_is_compared_as_the_float_and_counted_as_rounded() {
    // The writer writes the shortest decimal that reads back to the float the client reads:
    // the comparison with the input must take each of these as rounded, not as an error.
    for (value, shortest) in [
        ("0.30000000000000004", "0.3"),
        ("9007199254740993", "9007199000000000"),
        ("18446744073709551615", "18446744000000000000"),
        ("16777217", "16777216"),
    ] {
        for member in ["depthBias", "slopeScaledDepthBias"] {
            let text = wrapped(&format!(r#""x": {{"{member}": {value}}}"#));
            let written = round_trip(&text);
            let float: f32 = value.parse().unwrap();
            let number = written
                .split_once(&format!("\"{member}\": "))
                .and_then(|(_, rest)| rest.lines().next())
                .unwrap_or_else(|| panic!("{member} {value}: {written}"));
            assert_eq!(number.parse::<f32>().ok(), Some(float), "{member} {value}");
            assert_eq!(
                number.parse::<f64>().ok(),
                shortest.parse::<f64>().ok(),
                "{member} {value}: {number}"
            );
            let found = rewrites(&text, &written);
            let expected = Rewrites {
                rounded: 1,
                ..Rewrites::default()
            };
            assert_eq!(found, Ok(expected), "{member} {value}: {written}");
        }
    }
    // A number that is another float is still an error.
    assert!(rewrites(r#"{"a": 0.30000000000000004}"#, r#"{"a": 0.31}"#).is_err());
    assert!(rewrites(r#"{"a": 16777217}"#, r#"{"a": 16777218}"#).is_err());
}

/// The members of a material body are written in the reader's order (`states` before
/// `defines`, each with its `+` and `-` forms), whatever order the file had them in. The
/// game reads each member by its key, in its own fixed order (it parses states, then defines, …, each looking up the plain, the `+` and the `-` key),
/// so the order of the members in the text changes nothing it reads: the written file is
/// the same material, and reads back as the same value.
#[test]
fn the_members_of_a_body_are_written_in_the_reader_s_order_and_read_back_equal() {
    let text = flat(
        r#""base": {"+defines": ["FANCY"], "+states": ["Blending"], "vertexShader": "a.vertex"},
           "child:base": {"-defines": ["FANCY"], "+defines": ["PLAIN"], "-states": ["Blending"]}"#,
    );
    let written = round_trip(&text);
    let at = |member: &str| {
        written
            .find(member)
            .unwrap_or_else(|| panic!("no {member} in {written}"))
    };
    assert!(at(r#""+states""#) < at(r#""+defines""#), "{written}");
    assert!(at(r#""-states""#) < at(r#""-defines""#), "{written}");
    // Every member and every value of the file is in the text, and nothing else.
    let sorted = |text: &str| {
        let mut tokens: Vec<String> = text
            .split(|c: char| c.is_whitespace() || matches!(c, '{' | '}' | '[' | ']' | ',' | ':'))
            .filter(|token| !token.is_empty())
            .map(str::to_owned)
            .collect();
        tokens.sort();
        tokens
    };
    assert_eq!(sorted(&written), sorted(&text), "{written}");
}

#[test]
fn every_generated_document_that_loads_writes_text_that_loads_back_equal() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut loaded, mut rejected) = (0, 0);
    let (mut total, mut as_authored) = (Rewrites::default(), 0);
    for n in 0..6000 {
        let text = document(&mut rng);
        let Ok(first) = parse_at("materials/gen.material", &text) else {
            rejected += 1;
            continue;
        };
        loaded += 1;
        // A document that loaded has no value the writer cannot spell: it is never refused.
        let written = first
            .to_json()
            .unwrap_or_else(|error| panic!("#{n} not written: {error}\n{text}"));
        let second = parse_at("materials/gen.material", &written).unwrap_or_else(|rejected| {
            panic!(
                "#{n} the written text is refused: {:#?}\n{text}\n{written}",
                rejected.diagnostics
            )
        });
        assert_eq!(*first, *second, "#{n}\n{text}\n{written}");
        assert_eq!(second.to_json().unwrap(), written, "#{n}\n{text}");
        // The written text is the input as a JSON value, but for what the first read
        // reported as rewritten.
        let findings = rendered(first.diagnostics().iter());
        let found = compared_with_the_input(n, &text, &written, &findings, Read::File);
        as_authored += usize::from(found.is_none());
        total.add(found);
        // Nothing the reader drops is written: the second read drops nothing.
        let dropped = rendered(second.diagnostics().iter())
            .into_iter()
            .filter(|finding| finding.0 == "core/invalid_type")
            .filter(|finding| {
                let last = finding.2.rsplit('/').next().unwrap_or_default();
                last.parse::<usize>().is_ok()
            })
            .count();
        assert_eq!(dropped, 0, "#{n}\n{text}\n{written}");
    }
    // The generator reaches both outcomes in number.
    assert!(loaded > 2000, "{loaded} loaded");
    assert!(rejected > 500, "{rejected} rejected");
    // Most documents are written as authored, and each kind of rewrite occurs.
    eprintln!("generated documents: {loaded} loaded, {as_authored} written as authored, {total:?}");
    assert!(as_authored > 1000, "{as_authored} as authored");
    assert!(total.dropped > 100, "{total:?}");
    assert!(total.clamped > 20, "{total:?}");
    assert!(total.rounded > 0, "{total:?}");
}

#[test]
fn every_built_value_is_written_as_text_that_reads_back_equal_or_is_refused() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let (mut written_count, mut refused) = (0, 0);
    for n in 0..4000 {
        let materials = (0..rng.below(4))
            .map(|_| {
                let key = match rng.below(8) {
                    0 => MaterialKey {
                        extend: rng.chance(2),
                        name: rng.pick(&["a", "a:b", "", "+a"]).to_owned(),
                        parent: rng
                            .chance(2)
                            .then(|| rng.pick(&["p", "p:q", ""]).to_owned()),
                    },
                    _ => MaterialKey::parse(rng.pick(MATERIAL_KEYS)),
                };
                (key, built(&mut rng, 0))
            })
            .collect();
        let form = match rng.below(5) {
            0 => MaterialFileForm::Single {
                stem: "gen".to_owned(),
                wrapper: None,
            },
            1 | 2 => MaterialFileForm::Wrapped {
                version: SemVersion::parse(rng.pick(&["1.0.0", "1.0.0+b", "1.0.1", "2.0.0"]))
                    .unwrap(),
            },
            _ => MaterialFileForm::Flat,
        };
        let mut value = MaterialFile {
            form,
            materials,
            extra: UnknownMembers::default(),
        };
        if let MaterialFileForm::Single { .. } = value.form
            && rng.chance(2)
        {
            let mut def = built(&mut rng, 0);
            def.vertex_shader = Some("shaders/gen.vertex".to_owned());
            value.materials = [(MaterialKey::new("gen"), def)].into_iter().collect();
        }
        if rng.chance(10) {
            let stray = ["5", "{}", "null", "\"s\""][rng.below(4)];
            let key = rng.pick(&["n", "materials", "vertexShader"]);
            value.extra.insert(
                key.to_owned(),
                bedrock_addon_json::from_str_jsonc(stray).unwrap(),
            );
        }
        match value.to_json() {
            Ok(text) => {
                written_count += 1;
                let read = parse_at("materials/gen.material", &text).unwrap_or_else(|rejected| {
                    panic!(
                        "#{n} written text is refused: {:#?}\n{text}",
                        rejected.diagnostics
                    )
                });
                // The key rules of a merge are never written: a file read on its own has none.
                for def in value.materials.values_mut() {
                    def.key_rules = None;
                }
                assert_eq!(*read, value, "#{n}\n{text}");
            }
            Err(EncodeError::NotRepresentable { .. }) => refused += 1,
            Err(other) => panic!("#{n}: {other}"),
        }
    }
    assert!(written_count > 300, "{written_count} written");
    assert!(refused > 300, "{refused} refused");
}

#[test]
#[should_panic(expected = "dropped without a finding at x/defines/1")]
fn a_drop_is_matched_with_a_finding_at_its_own_path() {
    // One element is missing from the written text and one finding says that an element
    // was dropped, of another array: the counts agree, the places do not.
    let finding = crate::common::finding(
        "core/invalid_type",
        bedrock_addon_core::diagnostic::Severity::Info,
        "x/states/1",
        "",
    );
    compared_with_the_input(
        0,
        r#"{"x": {"states": ["Blending", "Wireframe"], "defines": ["A", 5]}}"#,
        r#"{"x": {"states": ["Blending", "Wireframe"], "defines": ["A"]}}"#,
        &[finding],
        Read::File,
    );
}

/// 2^64: the first integer past 64 bits, a token core reads as the double it spells.
const TWO_64: &str = "18446744073709551616";

/// 2^128: past the floats, inside the doubles.
const TWO_128: &str = "340282366920938463463374607431768211456";

/// 2^64 as the double it is.
const TWO_64_AS_F64: f64 = 18_446_744_073_709_551_616.0;

/// An integer of 400 nines: past the doubles, read as an infinity and clamped like `1e999`.
fn past_the_doubles() -> String {
    "9".repeat(400)
}

/// A flat file whose `x` has the one member `key` with the number `number`.
fn member(key: &str, number: &str) -> String {
    flat(&format!(r#""x": {{"{key}": {number}}}"#))
}

/// The one finding of a number out of a member's range, at `x/<key>`.
fn invalid(key: &str) -> Vec<(&'static str, String)> {
    vec![("core/invalid_value", format!("x/{key}"))]
}

/// The number `key` holds in `def`'s unknown members.
fn number_of(def: &MaterialDef, key: &str) -> Option<f64> {
    let kept = def.extra.get(key).and_then(|value| value.as_number());
    kept.map(Number::as_f64)
}

/// One rewrite of `kind`, nothing else.
fn one_clamped() -> Rewrites {
    Rewrites {
        clamped: 1,
        ..Rewrites::default()
    }
}

#[test]
fn an_integer_beyond_64_bits_turns_the_stencil_reference_override_on_and_is_written_as_its_double()
{
    let text = member("stencilRefOverride", TWO_64);
    assert_eq!(found_at(&text), []);
    let (x, written) = x_and_written(&text);
    let held = x.stencil_ref_override.expect("read");
    assert_eq!(held, StencilRefOverride::Number(TWO_64_AS_F64));
    assert!(held.is_on());
    assert!(
        written.contains(r#""stencilRefOverride": 1.8446744073709552e19"#),
        "{written}"
    );
    assert_eq!(rewrites(&text, &written), Ok(Rewrites::default()));
}

#[test]
fn an_integer_past_the_doubles_is_the_largest_double_in_the_stencil_reference_override() {
    let text = member("stencilRefOverride", &past_the_doubles());
    assert_eq!(found_at(&text), invalid("stencilRefOverride"));
    let (x, written) = x_and_written(&text);
    assert_eq!(
        x.stencil_ref_override,
        Some(StencilRefOverride::Number(f64::MAX))
    );
    assert_eq!(rewrites(&text, &written), Ok(one_clamped()));
}

#[test]
fn an_integer_of_2_64_is_a_bias_rounded_to_the_float_without_a_finding() {
    for key in ["depthBias", "slopeScaledDepthBias"] {
        let text = member(key, TWO_64);
        assert_eq!(found_at(&text), [], "{key}");
        let (x, written) = x_and_written(&text);
        let bias = if key == "depthBias" {
            x.depth_bias
        } else {
            x.slope_scaled_depth_bias
        };
        assert_eq!(bias, Some(1.844_674_4e19), "{key}");
        let rounded = Rewrites {
            rounded: 1,
            ..Rewrites::default()
        };
        assert_eq!(rewrites(&text, &written), Ok(rounded), "{key}\n{written}");
    }
}

#[test]
fn an_integer_past_the_floats_is_the_largest_float_of_its_sign_as_a_bias() {
    let digits = past_the_doubles();
    for key in ["depthBias", "slopeScaledDepthBias"] {
        for wide in [TWO_128, digits.as_str()] {
            for (sign, expected) in [("", f32::MAX), ("-", f32::MIN)] {
                let text = member(key, &format!("{sign}{wide}"));
                assert_eq!(found_at(&text), invalid(key), "{key} {sign}{wide}");
                let (x, written) = x_and_written(&text);
                let bias = if key == "depthBias" {
                    x.depth_bias
                } else {
                    x.slope_scaled_depth_bias
                };
                assert_eq!(bias, Some(expected), "{key} {sign}{wide}");
                assert_eq!(
                    rewrites(&text, &written),
                    Ok(one_clamped()),
                    "{key} {sign}{wide}"
                );
            }
        }
    }
}

#[test]
fn an_integer_beyond_64_bits_is_out_of_range_for_the_stencil_reference_and_masks_and_kept() {
    let digits = past_the_doubles();
    for key in ["stencilRef", "stencilReadMask", "stencilWriteMask"] {
        for (wide, kept, rewritten) in [
            (TWO_64, TWO_64_AS_F64, Rewrites::default()),
            (digits.as_str(), f64::MAX, one_clamped()),
        ] {
            let text = member(key, wide);
            assert_eq!(found_at(&text), invalid(key), "{key} {wide}");
            let (x, written) = x_and_written(&text);
            assert_eq!(number_of(&x, key), Some(kept), "{key} {wide}");
            assert_eq!(
                (x.stencil_ref, x.stencil_read_mask, x.stencil_write_mask),
                (None, None, None)
            );
            assert_eq!(rewrites(&text, &written), Ok(rewritten), "{key} {wide}");
        }
    }
}

#[test]
fn an_integer_beyond_64_bits_in_a_member_no_reader_looks_up_is_kept_as_its_double() {
    let text = member("custom", TWO_64);
    assert_eq!(found_at(&text), []);
    let (x, written) = x_and_written(&text);
    assert_eq!(number_of(&x, "custom"), Some(TWO_64_AS_F64));
    assert!(
        written.contains(r#""custom": 1.8446744073709552e19"#),
        "{written}"
    );
    let text = member("custom", &past_the_doubles());
    assert_eq!(found_at(&text), invalid("custom"));
    assert_eq!(number_of(&x_and_written(&text).0, "custom"), Some(f64::MAX));
}

/// The findings of reading `text`, which must load, each as one line.
fn noted(text: &str) -> Vec<String> {
    rendered(parse(text).expect("loads").diagnostics().iter())
        .into_iter()
        .map(|finding| format!("{finding:?}"))
        .collect()
}

/// A negative zero is not lost in silence. Where the member holds a float (the two biases, and
/// the number form of `stencilRefOverride`) the sign is held and written: `-0.0`.
#[test]
fn a_negative_zero_of_a_float_member_is_written_with_its_sign() {
    for member in ["depthBias", "slopeScaledDepthBias", "stencilRefOverride"] {
        for zero in ["-0.0", "-0e0"] {
            let text = wrapped(&format!(r#""x": {{"{member}": {zero}}}"#));
            assert_eq!(noted(&text), [] as [&str; 0], "{member} {zero}");
            let written = round_trip(&text);
            assert!(
                written.contains(&format!("\"{member}\": -0.0\n")),
                "{member} {zero}: {written}"
            );
            assert_written_as_authored(&text, &written);
        }
    }
}

/// Where a member holds an unsigned integer (the reference and the two masks) there is no
/// sign to hold: the file's `-0.0` is written `0`, and the load notes it at the member. The
/// written `0` reads back to the same value without the note.
#[test]
fn a_negative_zero_of_an_unsigned_member_is_written_as_0_with_a_note() {
    for member in ["stencilRef", "stencilReadMask", "stencilWriteMask"] {
        for zero in ["-0.0", "-0e0"] {
            let text = wrapped(&format!(r#""x": {{"{member}": {zero}}}"#));
            let found = noted(&text);
            assert_eq!(found.len(), 1, "{member} {zero}: {found:?}");
            assert!(
                found[0].contains("core/value_rewritten") && found[0].contains("Info"),
                "{member} {zero}: {found:?}"
            );
            let first = parse(&text).expect("loads");
            let written = first.to_json().expect("writes");
            let second = parse(&written).expect("the written text loads");
            assert_eq!(*first, *second, "{written}");
            assert_eq!(noted(&written), [] as [&str; 0], "{written}");
            assert!(
                written.contains(&format!("\"{member}\": 0\n")),
                "{member} {zero}: {written}"
            );
            assert_written_as_authored(&text, &written);
        }
    }
}

/// The integer token `-0` is the integer 0 in every member, and the other zeros and whole
/// numbers are written as before, without a note.
#[test]
fn an_integer_zero_has_no_sign_and_a_whole_number_is_written_as_an_integer() {
    for member in [
        "depthBias",
        "slopeScaledDepthBias",
        "stencilRefOverride",
        "stencilRef",
        "stencilReadMask",
        "stencilWriteMask",
    ] {
        for (value, token) in [("-0", "0"), ("0.0", "0"), ("0", "0"), ("1.0", "1")] {
            let text = wrapped(&format!(r#""x": {{"{member}": {value}}}"#));
            assert_eq!(noted(&text), [] as [&str; 0], "{member} {value}");
            let written = round_trip(&text);
            assert!(
                written.contains(&format!("\"{member}\": {token}\n")),
                "{member} {value}: {written}"
            );
            assert_written_as_authored(&text, &written);
        }
    }
}

#[test]
fn the_stencil_reference_override_is_written_as_it_was_written() {
    // Vanilla's `ui.material` writes `"stencilRefOverride": 0`, and its file is written back
    // as authored. A number stays the number (`0.0` is the number 0), a boolean the boolean.
    for value in ["0", "1", "-1", "2.5", "true", "false"] {
        let text = wrapped(&format!(r#""x": {{"stencilRefOverride": {value}}}"#));
        let written = round_trip(&text);
        assert_written_as_authored(&text, &written);
        assert!(
            written.contains(&format!("\"stencilRefOverride\": {value}\n")),
            "{value}: {written}"
        );
    }
    let text = wrapped(r#""x": {"stencilRefOverride": 0.0}"#);
    assert_written_as_authored(&text, &round_trip(&text));
}

#[test]
fn a_stencil_reference_override_that_is_no_finite_number_is_refused_with_its_path() {
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let def = MaterialDef {
            stencil_ref_override: Some(StencilRefOverride::Number(number)),
            ..MaterialDef::default()
        };
        assert_eq!(
            refused(&flat_file(vec![("x", def)])),
            "x/stencilRefOverride",
            "{number}"
        );
    }
}

#[test]
fn a_single_material_inside_a_wrapper_is_written_back_in_its_wrapper() {
    let document = parse_at("materials/foo.material", SINGLE_IN_A_WRAPPER).expect("loads");
    let written = document.to_json().expect("writes");
    assert!(written.contains("\"version\": \"1.0.0\""), "{written}");
    let again = parse_at("materials/foo.material", &written).expect("reads back");
    assert_eq!(*again, *document);
}

#[test]
fn a_refused_write_names_the_path_a_finding_of_the_file_would_have() {
    // A finding of a wrapped file is below `materials`: what `to_json` refuses is too.
    let mut value = file(&wrapped(r#""x": {}"#)).value().clone();
    value.materials[0].blend_src = Some("Bad".to_owned());
    assert_eq!(refused(&value), "materials/x/blendSrc");
}
