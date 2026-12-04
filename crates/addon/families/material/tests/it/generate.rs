//! Generated input for the round trips: documents written as text over every member's forms,
//! and values built in code, each from a seeded [`Rng`]; and the comparison of a written text
//! with the input it was read from.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon_family_material::{
    KeyRules, Listed, MaterialDef, SamplerState, StencilFace, Variant, VertexField,
};

use crate::common::{Rendered, Rewrites, Rng, rewrites_at};

/// The kind of file a written text is compared for: what its reader drops differs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Read {
    /// A `.material` file.
    File,
    /// A list file.
    List,
}

/// Whether `finding` of a read says that what the input has at `place` was dropped: an
/// `InvalidType` finding at that very path (an element of an array or a variant body of a
/// `.material` file; an element or a define of a list), or, in a list, the
/// finding of the `path` of the entry at `place`, missing or no string.
pub fn says_dropped(finding: &Rendered, place: &str, read: Read) -> bool {
    let entry_path = matches!(
        finding.0,
        "core/invalid_type" | "core/missing_required_field"
    ) && finding.2.strip_suffix("/path") == Some(place);
    (finding.0 == "core/invalid_type" && finding.2 == place) || (read == Read::List && entry_path)
}

/// The written text against the input, as JSON values: equal, or the rewrites the first read
/// reported. The differences are returned for the test's totals.
#[track_caller]
pub fn compared_with_the_input(
    n: usize,
    text: &str,
    written: &str,
    findings: &[Rendered],
    read: Read,
) -> Rewrites {
    let (found, dropped_at) = rewrites_at(text, written)
        .unwrap_or_else(|error| panic!("#{n} not written as authored: {error}\n{text}\n{written}"));
    // Nothing is dropped without a finding at its own place.
    for place in &dropped_at {
        assert!(
            findings
                .iter()
                .any(|finding| says_dropped(finding, place, read)),
            "#{n} dropped without a finding at {place}: {findings:#?}\n{text}\n{written}"
        );
    }
    // Nothing is clamped without a finding of the kind.
    let invalid = findings
        .iter()
        .filter(|finding| finding.0 == "core/invalid_value")
        .count();
    assert!(
        found.clamped <= invalid,
        "#{n} {found:?}\n{text}\n{written}"
    );
    found
}

/// An integer of 400 digits.
pub const WIDE_INTEGER: &str = "1234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890";

/// Values of every JSON type, the valid forms of each member among them.
pub const VALUES: &[&str] = &[
    "null",
    "true",
    "false",
    "0",
    "7",
    "8",
    "300",
    "-1",
    "1.5",
    "3.0",
    "4294967295",
    "4294967296",
    "1e39",
    "-1e999",
    // Numbers no float holds: written as the shortest decimal of the float.
    "0.30000000000000004",
    "9007199254740993",
    "18446744073709551615",
    "-0.0",
    // Integers past 64 bits, which core reads as the double each spells: 2^64, and
    // one of 400 digits, past the doubles and clamped like `1e999`.
    "18446744073709551616",
    WIDE_INTEGER,
    "\"\"",
    "\"Less\"",
    "\"Keep\"",
    "\"One\"",
    "\"Point\"",
    "\"Clamp\"",
    "\"Pixel\"",
    "\"UV0\"",
    "\"Both\"",
    "\"Line\"",
    "\"Blending\"",
    "\"PolygonOffset\"",
    "\"Nope\"",
    "\"shaders/entity.vertex\"",
    "[]",
    "{}",
    "[\"Blending\", \"A\", 5]",
    "[[\"R8_UNORM\"], \"R8_UNORM\", [\"nope\", 1]]",
];

/// Every key the readers look up, with prefixes, misspellings and unknown ones.
pub const KEYS: &[&str] = &[
    "states",
    "+states",
    "-states",
    "defines",
    "+defines",
    "-defines",
    "samplerStates",
    "+samplerStates",
    "-samplerStates",
    "variants",
    "+variants",
    "-variants",
    "vertexShader",
    "fragmentShader",
    "geometryShader",
    "depthFunc",
    "frontFace",
    "backFace",
    "stencilRefOverride",
    "stencilRef",
    "stencilReadMask",
    "stencilWriteMask",
    "blendSrc",
    "blendDst",
    "alphaSrc",
    "alphaDst",
    "vertexFields",
    "depthBias",
    "slopeScaledDepthBias",
    "msaaSupport",
    "primitiveMode",
    "renderTargetFormats",
    "isAnimatedTexture",
    "+vertexShader",
    "-depthBias",
    "varient",
    "+variant",
    "vrGeometryShader",
    "version",
    "extra",
    "key_rules",
];

pub const SUB_KEYS: &[&str] = &[
    "samplerIndex",
    "textureFilter",
    "textureWrap",
    "shaderStage",
    "comparisonFunc",
    "+textureFilter",
    "stencilFunc",
    "stencilFailOp",
    "stencilDepthFailOp",
    "stencilPassOp",
    "-stencilFunc",
    "stencilPass",
    "field",
    "note",
];

pub const MATERIAL_KEYS: &[&str] = &[
    "a",
    "b:a",
    "+a",
    "c:b:a",
    "d:",
    ":e",
    "+",
    "materials",
    "version",
    "vertexShader",
    "a:x",
    "f.g",
];

/// An object of sub-members (a face, a sampler entry, a vertex field).
pub fn sub_object(rng: &mut Rng) -> String {
    let members: Vec<String> = (0..rng.below(4))
        .map(|_| format!("\"{}\": {}", rng.pick(SUB_KEYS), rng.pick(VALUES)))
        .collect();
    format!("{{{}}}", members.join(", "))
}

/// The value of one member: a plausible one for its key, or any value at all.
pub fn member_value(rng: &mut Rng, key: &str, depth: usize) -> String {
    if rng.chance(3) {
        return rng.pick(VALUES).to_owned();
    }
    let bare = key.trim_start_matches(['+', '-']);
    match bare {
        "samplerStates" | "vertexFields" => {
            let entries: Vec<String> = (0..rng.below(3))
                .map(|_| {
                    if rng.chance(6) {
                        rng.pick(VALUES).to_owned()
                    } else {
                        sub_object(rng)
                    }
                })
                .collect();
            format!("[{}]", entries.join(", "))
        }
        "frontFace" | "backFace" => sub_object(rng),
        "variants" if depth < 3 => {
            let entries: Vec<String> = (0..rng.below(3))
                .map(|_| {
                    let bodies: Vec<String> = (0..rng.below(3))
                        .map(|_| {
                            let name = rng.pick(&["skinning", "a", "a.b", "color"]);
                            let body = if rng.chance(8) {
                                rng.pick(VALUES).to_owned()
                            } else {
                                material(rng, depth + 1)
                            };
                            format!("\"{name}\": {body}")
                        })
                        .collect();
                    format!("{{{}}}", bodies.join(", "))
                })
                .collect();
            format!("[{}]", entries.join(", "))
        }
        _ => rng.pick(VALUES).to_owned(),
    }
}

/// One material body.
pub fn material(rng: &mut Rng, depth: usize) -> String {
    let members: Vec<String> = (0..rng.below(6))
        .map(|_| {
            let key = rng.pick(KEYS);
            format!("\"{key}\": {}", member_value(rng, key, depth))
        })
        .collect();
    format!("{{{}}}", members.join(", "))
}

/// One document: any of the root forms, with materials and stray root members.
pub fn document(rng: &mut Rng) -> String {
    let mut members: Vec<String> = (0..rng.below(5))
        .map(|_| {
            let value = if rng.chance(8) {
                rng.pick(VALUES).to_owned()
            } else {
                material(rng, 0)
            };
            format!("\"{}\": {value}", rng.pick(MATERIAL_KEYS))
        })
        .collect();
    match rng.below(6) {
        // A wrapper the client unwraps.
        0 | 1 => {
            let version = rng.pick(&["1.0.0", "1.0.0+build"]);
            members.insert(0, format!("\"version\": \"{version}\""));
            format!("{{\"materials\": {{{}}}}}", members.join(", "))
        }
        // A wrapper it does not.
        2 => {
            let version = rng.pick(&["\"1.0.1\"", "\"\"", "1", "\"1.0.0-beta\""]);
            members.push(format!("\"version\": {version}"));
            let extra = if rng.chance(2) { ", \"other\": {}" } else { "" };
            format!("{{\"materials\": {{{}}}{extra}}}", members.join(", "))
        }
        // The single form.
        3 => {
            let mut body = material(rng, 0);
            body.insert_str(1, "\"vertexShader\": \"shaders/x.vertex\", ");
            body.replace(", }", "}")
        }
        // The flat form.
        _ => format!("{{{}}}", members.join(", ")),
    }
}

/// One of the words a material states hold, or a word it does not.
pub fn word(rng: &mut Rng) -> String {
    rng.pick(&["Less", "One", "Keep", "Point", "UV0", "Nope", "", "Both"])
        .to_owned()
}

/// One of the floats a material holds, or one the writer cannot spell as a number.
pub fn float(rng: &mut Rng) -> f32 {
    [
        0.0,
        1.5,
        -3.0,
        0.1,
        f32::MAX,
        f32::MIN,
        f32::NAN,
        f32::INFINITY,
    ][rng.below(8)]
}

/// Puts random members into `def`.
pub fn sprinkle(rng: &mut Rng, def: &mut MaterialDef) {
    if rng.chance(3) {
        def.vertex_shader = Some(word(rng));
    }
    if rng.chance(4) {
        def.depth_func = Some(word(rng));
    }
    if rng.chance(4) {
        def.depth_bias = Some(float(rng));
    }
    if rng.chance(6) {
        def.slope_scaled_depth_bias = Some(float(rng));
    }
    if rng.chance(4) {
        def.stencil_ref = Some([0, 300, u32::MAX][rng.below(3)]);
    }
    if rng.chance(4) {
        def.front_face = Some(StencilFace {
            stencil_func: rng.chance(2).then(|| word(rng)),
            ..StencilFace::default()
        });
    }
    if rng.chance(4) {
        def.sampler_states.add = Some(vec![SamplerState {
            sampler_index: rng.chance(2).then(|| [0, 7, 8][rng.below(3)]),
            texture_filter: rng.chance(2).then(|| word(rng)),
            ..SamplerState::default()
        }]);
    }
    if rng.chance(4) {
        def.vertex_fields = Some(vec![VertexField {
            field: rng.chance(2).then(|| word(rng)),
            ..VertexField::default()
        }]);
    }
    if rng.chance(5) {
        def.render_target_formats = Some(vec![vec![word(rng)], vec![]]);
    }
    if rng.chance(5) {
        let value = ["true", "null", "{}", "5"][rng.below(4)];
        def.is_animated_texture = Some(bedrock_addon_json::from_str_jsonc(value).unwrap());
    }
    if rng.chance(8) {
        def.key_rules = Some(KeyRules::Legacy);
    }
    if rng.chance(5) {
        let key = rng.pick(&["vertexShader", "custom", "+states", "states", "varient"]);
        let value = ["\"s\"", "null", "[]", "5"][rng.below(4)];
        def.extra.insert(
            key.to_owned(),
            bedrock_addon_json::from_str_jsonc(value).unwrap(),
        );
    }
}

/// A random built definition, with the things a reader would never produce among them.
pub fn built(rng: &mut Rng, depth: usize) -> MaterialDef {
    let strings = |rng: &mut Rng| -> Option<Vec<String>> {
        rng.chance(3).then(|| {
            (0..rng.below(3))
                .map(|_| {
                    rng.pick(&["Blending", "A", "PolygonOffset", "x"])
                        .to_owned()
                })
                .collect()
        })
    };
    let listed = |rng: &mut Rng| Listed {
        replace: strings(rng),
        add: strings(rng),
        sub: strings(rng),
    };
    let mut def = MaterialDef {
        states: listed(rng),
        defines: listed(rng),
        ..MaterialDef::default()
    };
    sprinkle(rng, &mut def);
    if depth < 2 && rng.chance(3) {
        let bodies = (0..rng.below(3))
            .map(|_| {
                let name = rng.pick(&["skinning", "a", "a.b"]).to_owned();
                (name, built(rng, depth + 1))
            })
            .collect();
        let list = Some(vec![Variant(bodies)]);
        match rng.below(3) {
            0 => def.variants.replace = list,
            1 => def.variants.add = list,
            _ => def.variants.sub = list,
        }
    }
    def
}
