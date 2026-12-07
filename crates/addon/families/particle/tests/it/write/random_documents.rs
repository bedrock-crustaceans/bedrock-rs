//! Six thousand generated documents over the forms of every member of every component: each
//! one that loads writes text that loads back equal.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::version::known;
use bedrock_addon_family_particle::{Curve, ParticleEffect};
use bedrock_addon_json::{EncodeError, Value};

use crate::common::{at, context, findings, json, load, texts};

/// A small deterministic generator (xorshift): the same documents on every run.
///
/// A `clean` document takes only the forms the 1.20.80 reader accepts (those before the
/// [`BAD`] of a list) and leaves out no required member, so most of them load in that era
/// too; the others take every form.
struct Rng {
    state: u64,
    clean: bool,
    /// Whether the text is decorated ([`object`]), and the stream the decorations are drawn
    /// from: apart from the content's, so that a document can be had with and without.
    decorate: bool,
    style: u64,
}

/// Separates the forms the 1.20.80 reader accepts from those it refuses.
const BAD: &str = "|";

impl Rng {
    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    fn pick<'a>(&mut self, options: &[&'a str]) -> &'a str {
        let good = options
            .iter()
            .position(|o| *o == BAD)
            .unwrap_or(options.len());
        let options: Vec<&str> = if self.clean {
            options[..good].to_vec()
        } else {
            options.iter().copied().filter(|o| *o != BAD).collect()
        };
        options[usize::try_from(self.next() % options.len() as u64).unwrap()]
    }

    fn next_style(&mut self) -> u64 {
        self.style ^= self.style << 13;
        self.style ^= self.style >> 7;
        self.style ^= self.style << 17;
        self.style
    }

    fn chance(&mut self, of: u64) -> bool {
        self.next().is_multiple_of(of)
    }

    /// Whether to leave out a required member or break a shape: never in a clean document.
    fn spoil(&mut self, of: u64) -> bool {
        self.chance(of) && !self.clean
    }
}

/// The forms a Molang member takes.
const MOLANG: &[&str] = &[
    "0",
    "1",
    "-2.5",
    "1e39",
    "-1e39",
    "0.1",
    "16777217",
    "1.0",
    r#""variable.x""#,
    r#""1 +""#,
    r#""""#,
    r#"{"expression": "variable.y", "version": 12}"#,
    r#"{"expression": "", "version": 3}"#,
    r#"{"expression": "1", "version": -1}"#,
    BAD,
    "true",
    "null",
    "[]",
    "{}",
    r#"{"expression": 1}"#,
];
const FLOAT: &[&str] = &[
    "0", "0.5", "0.25", "0.1", BAD, "-1", "2", "1e39", r#""x""#, "null",
];
const BOOL: &[&str] = &["true", "false", BAD, "1", "null"];
const EVENTS: &[&str] = &[r#""e""#, r#"["e", "f"]"#, "[]", r#""""#, BAD, "[1]", "1"];
const DIRECTION: &[&str] = &[
    r#""inwards""#,
    r#""outwards""#,
    "[0, 1, 0]",
    BAD,
    r#""up""#,
    "[0, 1]",
    "1",
];
const COLOR: &[&str] = &[
    "[1, 0.5, 0]",
    "[1, 0.5, 0, 1]",
    r##""#FF00FF00""##,
    r#""red""#,
    r##"{"gradient": [[1, 1, 1], "#FFFFFF"], "interpolant": "variable.t"}"##,
    r##"{"gradient": {"0.0": [1, 1, 1, 1], "1.0": "#000000"}, "interpolant": 0.5}"##,
    BAD,
    "[1]",
    "1",
    r#"{"gradient": {}}"#,
    r#"{"interpolant": 1}"#,
];
const TIMELINE: &[&str] = &[r#"{"0.5": "e", "1": ["f"]}"#, "{}", BAD, "[]", "1"];
const LOOPING: &[&str] = &[
    r#"[{"distance": 1, "effects": "e"}]"#,
    "[]",
    BAD,
    r#"[{"distance": -1, "effects": "e"}]"#,
    r#"[{"effects": ["e"]}]"#,
    r#"[{"distance": 0}]"#,
    "[1]",
    "{}",
];
const PLANE: &[&str] = &[r#""x""#, "[0, 0, 1]", BAD, r#""w""#, "2"];
const BLOCKS: &[&str] = &[r#"["minecraft:air"]"#, "[]", BAD, "[1]", "1"];
const PLANE4: &[&str] = &[
    "[0, 1, 0, 0]",
    "[0, 1, 0, 1e39]",
    BAD,
    "[0, 1, 0]",
    r#"[0, "x", 0, 0]"#,
    "1",
];
const COLLISION_EVENTS: &[&str] = &[
    r#"{"event": "e"}"#,
    r#"[{"event": "e", "min_speed": 0.5}, {"event": "f", "min_speed": 3}]"#,
    "[]",
    BAD,
    r#"[{"min_speed": 1}]"#,
    r#"[{"event": "e", "min_speed": "x"}]"#,
    "[1]",
    "1",
];
const FACING: &[&str] = &[r#""lookat_xyz""#, r#""nonsense""#, BAD, "1"];
const BILLBOARD_DIRECTION: &[&str] = &[
    r#"{"mode": "custom", "custom_direction": [0, 1, 0]}"#,
    r#"{"mode": "custom"}"#,
    r#"{"mode": "derive_from_velocity", "min_speed_threshold": 0.1}"#,
    BAD,
    r#"{"mode": "sideways"}"#,
    r#"{"min_speed_threshold": 1e39}"#,
    "1",
];
const UV: &[&str] = &[
    r#"{"texture_width": 16, "texture_height": 16, "uv": [0, 0], "uv_size": [1, 1]}"#,
    r#"{"texturewidth": 16, "uv": ["variable.u", 0]}"#,
    r#"{"flipbook": {"base_UV": [0, 0], "size_UV": [1, 1], "step_UV": [1, 0], "frames_per_second": 8, "max_frame": "variable.f", "stretch_to_lifetime": true, "loop": false}}"#,
    BAD,
    r#"{"texture_width": 16.5}"#,
    r#"{"flipbook": {}}"#,
    r#"{"flipbook": 1}"#,
    "[]",
];
const LIGHTING: &[&str] = &["{}", r#"{"x": 1}"#, BAD, "1"];
const CHAIN_NODES: &[&str] = &[
    r#"{"0.0": {"value": 1, "slope": 0}, "1.0": {"left_value": 1, "right_value": 0, "left_slope": 1, "right_slope": 0}}"#,
    r#"{"0.0": {"left_value": 1}}"#,
    "{}",
    BAD,
    r#"{"0.0": 1}"#,
];
const EFFECT: &[&str] = &[
    r#"{"effect": "demo:other", "type": "emitter"}"#,
    r#"{"effect": "demo:other", "type": "particle_with_velocity", "pre_effect_expression": "variable.a = 1;"}"#,
    r#"{"effect": "demo:other", "type": "emitter_bound", "pre_effect_expression": 3}"#,
    BAD,
    r#"{"effect": "demo:other", "type": "none"}"#,
    r#"{"effect": 1, "type": "particle"}"#,
    r#"{"type": "particle"}"#,
    "1",
];
const SOUND: &[&str] = &[
    r#"{"event_name": "explode"}"#,
    BAD,
    r#"{"event_name": 1}"#,
    "{}",
    "1",
];
const WEIGHT: &[&str] = &[
    r#""weight": 1"#,
    r#""weight": -1"#,
    r#""weight": 0.5"#,
    BAD,
    r#""weight": "x""#,
    "",
];
const DESCRIPTION: &[&str] = &[
    r#"{"identifier": "demo:g", "basic_render_parameters": {"material": "m", "texture": "t"}}"#,
    r#"{"identifier": "demo:g", "basic_render_parameters": {"material": "", "texture": ""}}"#,
    BAD,
    r#"{"identifier": "demo:g", "basic_render_parameters": {"material": "m"}}"#,
    r#"{"identifier": "demo:g", "basic_render_parameters": {"material": 1, "texture": "t"}}"#,
    r#"{"identifier": "demo:g", "basic_render_parameters": {"material": "m", "texture": 1}}"#,
    r#"{"identifier": 1}"#,
    r#"{"identifier": "demo:g"}"#,
];

/// `"key": value` for an optional member, there two times in three.
fn member(rng: &mut Rng, key: &str, forms: &[&str], into: &mut Vec<String>) {
    if !rng.chance(3) {
        into.push(format!(r#""{key}": {}"#, rng.pick(forms)));
    }
}

/// `"key": value` for a member the 1.20.80 reader requires: left out only to spoil.
fn required(rng: &mut Rng, key: &str, forms: &[&str], into: &mut Vec<String>) {
    if !rng.spoil(4) {
        into.push(format!(r#""{key}": {}"#, rng.pick(forms)));
    }
}

/// An array of `count` Molang values, or (to spoil) another shape.
fn molang_array(rng: &mut Rng, count: usize) -> String {
    if rng.spoil(8) {
        return rng
            .pick(&["[0]", "1", r#""x""#, "[0, 0, 0, 0, 0]"])
            .to_owned();
    }
    let elements: Vec<&str> = (0..count).map(|_| rng.pick(MOLANG)).collect();
    format!("[{}]", elements.join(", "))
}

/// What a first copy of a member written twice holds: the last copy is the member.
const JUNK: &[&str] = &["1", "null", r#""junk""#, "{}", "[]", "[[1]]"];

/// The JSON object of `members` (`"key": value` each). In a decorated document one object of
/// four is written otherwise without saying anything else: a comment before a member, a
/// member written twice (the first copy holding junk), or a key whose first character is a
/// `\u` escape.
fn object(rng: &mut Rng, members: &[String]) -> String {
    if !rng.decorate || !rng.next_style().is_multiple_of(4) {
        return format!("{{{}}}", members.join(", "));
    }
    let mut out = Vec::new();
    for member in members {
        let (key, value) = member.split_once(r#"": "#).expect(r#""key": value"#);
        let key = &key[1..];
        // The version is the first textual `"format_version"` of the file (the game's
        // reader): a junk copy before it, or the key spelt with an escape, changes the version
        // read, not only the text. It is written plainly.
        if key == "format_version" {
            out.push(member.clone());
            continue;
        }
        let mut text = String::new();
        match rng.next_style() % 4 {
            0 => text.push_str("/* a comment, with \"quotes\" and { */ "),
            1 => text.push_str("// a comment to the end of its line: }\n"),
            2 => {
                let junk = JUNK[usize::try_from(rng.next_style() % JUNK.len() as u64).unwrap()];
                write!(text, r#""{key}": {junk}, "#).unwrap();
            }
            _ => {}
        }
        let mut letters = key.chars();
        match letters.next() {
            Some(first) if first.is_ascii() && rng.next_style().is_multiple_of(3) => {
                let rest = letters.as_str();
                write!(text, r#""\u{:04x}{rest}": {value}"#, first as u32).unwrap();
            }
            _ => text.push_str(member),
        }
        out.push(text);
    }
    format!("{{{}}}", out.join(", "))
}

/// What a generated component is written as.
enum Body {
    /// An object of these members.
    Members(Vec<String>),
    /// A value that is no object of members: an array, a number.
    Value(String),
}

/// `"key": [Molang; count]`, there two times in three.
fn array_member(rng: &mut Rng, key: &str, count: usize, into: &mut Vec<String>) {
    if !rng.chance(3) {
        into.push(format!(r#""{key}": {}"#, molang_array(rng, count)));
    }
}

/// An object of the optional members `keys`, each a Molang value.
fn molang_members(rng: &mut Rng, keys: &[&str]) -> Body {
    let mut m = Vec::new();
    for key in keys {
        member(rng, key, MOLANG, &mut m);
    }
    Body::Members(m)
}

/// Writes one component from the stream.
type Generator = fn(&mut Rng) -> Body;

/// The generator of each component of the family, by its name: every row of the family's
/// component table has one (`the_generator_names_every_component_of_the_family`).
const COMPONENTS: &[(&str, Generator)] = &[
    ("minecraft:emitter_initialization", |rng| {
        molang_members(rng, &["creation_expression", "per_update_expression"])
    }),
    ("minecraft:emitter_lifetime_events", |rng| {
        let mut m = Vec::new();
        member(rng, "creation_event", EVENTS, &mut m);
        member(rng, "expiration_event", EVENTS, &mut m);
        member(rng, "timeline", TIMELINE, &mut m);
        member(rng, "travel_distance_events", TIMELINE, &mut m);
        member(rng, "looping_travel_distance_events", LOOPING, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_lifetime_expression", |rng| {
        molang_members(rng, &["activation_expression", "expiration_expression"])
    }),
    ("minecraft:emitter_lifetime_looping", |rng| {
        molang_members(rng, &["active_time", "sleep_time"])
    }),
    ("minecraft:emitter_lifetime_once", |rng| {
        molang_members(rng, &["active_time"])
    }),
    ("minecraft:emitter_local_space", |rng| {
        let mut m = Vec::new();
        member(rng, "position", BOOL, &mut m);
        member(rng, "rotation", BOOL, &mut m);
        member(rng, "velocity", BOOL, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_rate_instant", |rng| {
        let mut m = Vec::new();
        required(rng, "num_particles", MOLANG, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_rate_manual", |rng| {
        let mut m = Vec::new();
        required(rng, "max_particles", MOLANG, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_rate_steady", |rng| {
        let mut m = Vec::new();
        required(rng, "spawn_rate", MOLANG, &mut m);
        required(rng, "max_particles", MOLANG, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_shape_box", |rng| {
        let mut m = Vec::new();
        if !rng.spoil(4) {
            m.push(format!(r#""half_dimensions": {}"#, molang_array(rng, 3)));
        }
        array_member(rng, "offset", 3, &mut m);
        member(rng, "surface_only", BOOL, &mut m);
        member(rng, "direction", DIRECTION, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_shape_custom", |rng| {
        let mut m = Vec::new();
        array_member(rng, "offset", 3, &mut m);
        array_member(rng, "direction", 3, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_shape_disc", |rng| {
        let mut m = Vec::new();
        array_member(rng, "offset", 3, &mut m);
        member(rng, "radius", MOLANG, &mut m);
        member(rng, "surface_only", BOOL, &mut m);
        member(rng, "plane_normal", PLANE, &mut m);
        member(rng, "direction", DIRECTION, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_shape_entity_aabb", |rng| {
        let mut m = Vec::new();
        member(rng, "surface_only", BOOL, &mut m);
        member(rng, "direction", DIRECTION, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_shape_point", |rng| {
        let mut m = Vec::new();
        array_member(rng, "offset", 3, &mut m);
        array_member(rng, "direction", 3, &mut m);
        Body::Members(m)
    }),
    ("minecraft:emitter_shape_sphere", |rng| {
        let mut m = Vec::new();
        array_member(rng, "offset", 3, &mut m);
        member(rng, "radius", MOLANG, &mut m);
        member(rng, "surface_only", BOOL, &mut m);
        member(rng, "direction", DIRECTION, &mut m);
        Body::Members(m)
    }),
    ("minecraft:particle_appearance_billboard", |rng| {
        let mut m = Vec::new();
        if !rng.spoil(4) {
            m.push(format!(r#""size": {}"#, molang_array(rng, 2)));
        }
        member(rng, "facing_camera_mode", FACING, &mut m);
        member(rng, "direction", BILLBOARD_DIRECTION, &mut m);
        member(rng, "uv", UV, &mut m);
        Body::Members(m)
    }),
    ("minecraft:particle_appearance_lighting", |rng| {
        Body::Value(rng.pick(LIGHTING).to_owned())
    }),
    ("minecraft:particle_appearance_tinting", |rng| {
        let mut m = Vec::new();
        required(rng, "color", COLOR, &mut m);
        Body::Members(m)
    }),
    ("minecraft:particle_expire_if_in_blocks", |rng| {
        Body::Value(rng.pick(BLOCKS).to_owned())
    }),
    ("minecraft:particle_expire_if_not_in_blocks", |rng| {
        Body::Value(rng.pick(BLOCKS).to_owned())
    }),
    ("minecraft:particle_initial_speed", |rng| {
        Body::Value(if rng.chance(2) {
            rng.pick(MOLANG).to_owned()
        } else {
            molang_array(rng, 3)
        })
    }),
    ("minecraft:particle_initial_spin", |rng| {
        molang_members(rng, &["rotation", "rotation_rate"])
    }),
    ("minecraft:particle_initialization", |rng| {
        molang_members(rng, &["per_update_expression", "per_render_expression"])
    }),
    ("minecraft:particle_kill_plane", |rng| {
        Body::Value(rng.pick(PLANE4).to_owned())
    }),
    ("minecraft:particle_lifetime_events", |rng| {
        let mut m = Vec::new();
        member(rng, "creation_event", EVENTS, &mut m);
        member(rng, "expiration_event", EVENTS, &mut m);
        member(rng, "timeline", TIMELINE, &mut m);
        Body::Members(m)
    }),
    ("minecraft:particle_lifetime_expression", |rng| {
        molang_members(rng, &["expiration_expression", "max_lifetime"])
    }),
    ("minecraft:particle_motion_collision", |rng| {
        let mut m = Vec::new();
        member(rng, "enabled", MOLANG, &mut m);
        member(rng, "collision_drag", FLOAT, &mut m);
        member(rng, "coefficient_of_restitution", FLOAT, &mut m);
        required(rng, "collision_radius", FLOAT, &mut m);
        member(rng, "expire_on_contact", BOOL, &mut m);
        member(rng, "events", COLLISION_EVENTS, &mut m);
        Body::Members(m)
    }),
    ("minecraft:particle_motion_dynamic", |rng| {
        let mut m = Vec::new();
        array_member(rng, "linear_acceleration", 3, &mut m);
        member(rng, "linear_drag_coefficient", MOLANG, &mut m);
        member(rng, "rotation_acceleration", MOLANG, &mut m);
        member(rng, "rotation_drag_coefficient", MOLANG, &mut m);
        Body::Members(m)
    }),
    ("minecraft:particle_motion_parametric", |rng| {
        let mut m = Vec::new();
        array_member(rng, "relative_position", 3, &mut m);
        array_member(rng, "direction", 3, &mut m);
        member(rng, "rotation", MOLANG, &mut m);
        Body::Members(m)
    }),
];

/// The generator's list is the family's component table: a component added to the family
/// without a generator fails here.
#[test]
fn the_generator_names_every_component_of_the_family() {
    use bedrock_addon_core::versioning::Family;
    use bedrock_addon_family_particle::history::ParticleFamily;
    let table: Vec<&str> = <ParticleFamily as Family>::components()
        .0
        .iter()
        .map(|row| row.name)
        .collect();
    let generated: Vec<&str> = COMPONENTS.iter().map(|(name, _)| *name).collect();
    assert_eq!(generated, table);
    assert_eq!(generated.len(), 29);
}

/// One generated component, as `"name": value`: one of the family's, or (one time in ten) a
/// key the family does not know.
fn component(rng: &mut Rng) -> String {
    if rng.chance(10) {
        let value = rng.pick(&["{}", "1", r#"{"a": [1]}"#]);
        let name = rng.pick(&[
            "demo:unknown",
            "minecraft:particle_appearance_camera_distance_fade",
            "",
        ]);
        return format!(r#""{name}": {value}"#);
    }
    let (name, body) = COMPONENTS[usize::try_from(rng.next() % COMPONENTS.len() as u64).unwrap()];
    let mut m = match body(rng) {
        Body::Members(m) => m,
        Body::Value(value) => return format!(r#""{name}": {value}"#),
    };
    if rng.spoil(12) {
        return format!(r#""{name}": {}"#, rng.pick(&["1", "[]", "null"]));
    }
    if rng.chance(10) {
        m.push(r#""unknown": 1"#.to_owned());
    }
    format!(r#""{name}": {}"#, object(rng, &m))
}

fn curve(rng: &mut Rng) -> String {
    let kind = rng.pick(&["linear", "bezier", "catmull_rom", "bezier_chain", "spiral"]);
    let mut m = Vec::new();
    if !rng.spoil(8) {
        m.push(format!(r#""type": "{kind}""#));
    }
    required(rng, "input", MOLANG, &mut m);
    member(rng, "horizontal_range", MOLANG, &mut m);
    let nodes = if kind == "bezier_chain" {
        rng.pick(CHAIN_NODES).to_owned()
    } else if rng.spoil(8) {
        "1".to_owned()
    } else {
        let count = (rng.next() % 6) as usize;
        let nodes: Vec<&str> = (0..count).map(|_| rng.pick(MOLANG)).collect();
        format!("[{}]", nodes.join(", "))
    };
    if !rng.spoil(8) {
        m.push(format!(r#""nodes": {nodes}"#));
    }
    object(rng, &m)
}

/// The forms of `log`: plain, and with every escape a JSON string has.
const LOG: &[&str] = &[
    r#""x""#,
    r#""a \"quoted\" \\ back\/slash,\ttab\nline é 😀 {}""#,
    r#""""#,
    BAD,
    "1",
];

fn event_members(rng: &mut Rng, depth: u32) -> Vec<String> {
    let mut m = Vec::new();
    member(rng, "expression", MOLANG, &mut m);
    member(rng, "log", LOG, &mut m);
    member(rng, "particle_effect", EFFECT, &mut m);
    member(rng, "sound_effect", SOUND, &mut m);
    if depth < 3 && rng.chance(3) {
        let nodes: Vec<String> = (0..rng.next() % 3)
            .map(|_| {
                let members = event_members(rng, depth + 1);
                object(rng, &members)
            })
            .collect();
        m.push(format!(r#""sequence": [{}]"#, nodes.join(", ")));
    }
    if depth < 3 && rng.chance(3) {
        let nodes: Vec<String> = (0..rng.next() % 3)
            .map(|_| {
                let mut option = event_members(rng, depth + 1);
                let weight = rng.pick(WEIGHT);
                if !weight.is_empty() {
                    option.insert(0, weight.to_owned());
                }
                object(rng, &option)
            })
            .collect();
        m.push(format!(r#""randomize": [{}]"#, nodes.join(", ")));
    }
    m
}

/// One generated document.
fn generated(rng: &mut Rng) -> String {
    rng.clean = !rng.chance(3);
    let version = rng.pick(&[
        "1.10.0", "1.20.79", "1.20.80", "1.26.10", "1.26.30", "1.26.70",
    ]);
    let mut components: Vec<String> = Vec::new();
    if !rng.chance(6) {
        components.push(r#""minecraft:emitter_lifetime_once": {"active_time": 1}"#.to_owned());
    }
    if !rng.spoil(6) {
        components.push(format!(
            r#""minecraft:emitter_rate_instant": {{"num_particles": {}}}"#,
            rng.pick(MOLANG)
        ));
    }
    // A component may come again: a member written twice keeps its last copy before
    // anything reads it, so the value has the last one.
    for _ in 0..rng.next() % 8 {
        components.push(component(rng));
    }
    let mut payload = Vec::new();
    if !rng.spoil(20) {
        payload.push(format!(r#""description": {}"#, rng.pick(DESCRIPTION)));
    }
    if !rng.spoil(20) {
        payload.push(format!(r#""components": {}"#, object(rng, &components)));
    }
    if rng.chance(2) {
        let curves: Vec<String> = (0..rng.next() % 3)
            .map(|i| format!(r#""variable.c{i}": {}"#, curve(rng)))
            .collect();
        payload.push(format!(r#""curves": {}"#, object(rng, &curves)));
    }
    if rng.chance(2) {
        let events: Vec<String> = (0..rng.next() % 3)
            .map(|i| {
                let members = event_members(rng, 0);
                format!(r#""e{i}": {}"#, object(rng, &members))
            })
            .collect();
        payload.push(format!(r#""events": {}"#, object(rng, &events)));
    }
    if rng.chance(15) {
        payload.push(r#""unknown": [1]"#.to_owned());
    }
    let payload = object(rng, &payload);
    let root = vec![
        format!(r#""format_version": "{version}""#),
        format!(r#""particle_effect": {payload}"#),
    ];
    object(rng, &root)
}

/// The findings that refuse: a kept error refuses nothing.
fn error_count(d: &Diagnostics) -> usize {
    d.iter().filter(|f| f.rejects()).count()
}

/// One difference between a document as authored and as written back.
#[derive(Debug)]
enum Difference {
    /// A number written as another number.
    Number(f64, f64),
    /// A member of the input that the output lacks.
    Gone,
    /// A member of the output that the input lacks.
    Added,
    /// Any other change of a value.
    Changed,
}

/// The differences between `input` and `output` as JSON values, member for member, each at
/// its `/`-separated path. Members are matched by key, not by position: their order in the
/// written text is the model's.
fn differences(input: &Value, output: &Value, path: &str, into: &mut Vec<(String, Difference)>) {
    if let (Some(input), Some(output)) = (input.as_object(), output.as_object()) {
        for (key, value) in input {
            let at = format!("{path}/{}", key.as_str());
            match output.get(key.as_str()) {
                Some(written) => differences(value, written, &at, into),
                None => into.push((at, Difference::Gone)),
            }
        }
        for (key, _) in output {
            if input.get(key.as_str()).is_none() {
                into.push((format!("{path}/{}", key.as_str()), Difference::Added));
            }
        }
    } else if let (Some(input), Some(output)) = (input.as_array(), output.as_array()) {
        if input.len() == output.len() {
            for (i, (value, written)) in input.iter().zip(output.iter()).enumerate() {
                differences(value, written, &format!("{path}/{i}"), into);
            }
        } else {
            into.push((path.to_owned(), Difference::Changed));
        }
    } else if let (Some(input), Some(output)) = (input.as_number(), output.as_number()) {
        let (input, output) = (input.as_f64(), output.as_f64());
        #[expect(clippy::float_cmp, reason = "any difference of the two doubles is one")]
        let differ = input != output;
        if differ {
            into.push((path.to_owned(), Difference::Number(input, output)));
        }
    } else if input != output {
        into.push((path.to_owned(), Difference::Changed));
    }
}

/// How often each recorded rewrite was seen between a document as authored and as written.
#[derive(Debug, Default)]
struct Rewrites {
    /// Documents compared: read at 1.20.80 or above.
    compared: usize,
    /// Of them, written exactly as authored but for `format_version`.
    as_authored: usize,
    /// `format_version` written as the newest, 1.26.70.
    format_version: usize,
    /// Documents authored at 1.26.70, whose `format_version` is written as it is.
    already_newest: usize,
    /// A number written as its nearest `f32`, without a finding (`16777217` as `16777216`).
    nearest_f32: usize,
    /// A number beyond `f32` written as the largest finite float (a warning).
    clamped: usize,
    /// `emitter_local_space`: `rotation` or `velocity` written `false` (a warning).
    local_space: usize,
    /// A curve of an unknown type, left out (a warning).
    curve_left_out: usize,
    /// A curve whose node count the game does not take, written with the nodes it
    /// has (no difference; counted so that the case is known to occur).
    curve_nodes_as_written: usize,
}

/// Classes the difference at `path`, which must be one of the recorded rewrites, each of
/// which but the first two comes with a finding of the load.
fn record(rewrites: &mut Rewrites, path: &str, difference: &Difference, input: &Value, what: &str) {
    let steps: Vec<&str> = path.split('/').collect();
    match (difference, steps.as_slice()) {
        (Difference::Changed, ["", "format_version"]) => rewrites.format_version += 1,
        (Difference::Number(read, written), _) => {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "the nearest f32 is the reading"
            )]
            let nearest = *read as f32;
            if nearest.is_finite() {
                // The shortest decimal of the nearest `f32`.
                let shortest: f64 = format!("{nearest:?}").parse().unwrap();
                assert_eq!(*written, shortest, "{path}: {what}");
                rewrites.nearest_f32 += 1;
            } else {
                let largest: f64 = format!("{:?}", f32::MAX.copysign(nearest)).parse().unwrap();
                assert_eq!(*written, largest, "{path}: {what}");
                rewrites.clamped += 1;
            }
        }
        (
            Difference::Changed,
            [
                "",
                "particle_effect",
                "components",
                "minecraft:emitter_local_space",
                "rotation" | "velocity",
            ],
        ) => rewrites.local_space += 1,
        (Difference::Gone, ["", "particle_effect", "curves", name]) => {
            let kind = at(input, &format!("particle_effect/curves/{name}/type"));
            let kind = kind.and_then(Value::as_str);
            assert_eq!(kind, Some("spiral"), "{path}: {what}");
            rewrites.curve_left_out += 1;
        }
        _ => panic!("{path}: {difference:?} is no recorded rewrite\n{what}"),
    }
}

/// The written text compared with the text as authored, for a document read at 1.20.80 or
/// above (a 1.10.0 one is written upgraded, which the upgrade tests pin).
fn compare_as_authored(
    rewrites: &mut Rewrites,
    authored: &str,
    document: &ParticleEffect,
    written: &str,
    warnings: usize,
) {
    // Of a member written twice the last copy is the member, as for the loader.
    let input = json(&bedrock_addon_json::last_wins(authored));
    let output = json(written);
    let mut found = Vec::new();
    differences(&input, &output, "", &mut found);
    let what = format!("{authored}\n{written}");
    let before = (
        rewrites.clamped,
        rewrites.local_space,
        rewrites.curve_left_out,
    );
    for (path, difference) in &found {
        record(rewrites, path, difference, &input, &what);
    }
    rewrites.compared += 1;
    rewrites.already_newest += usize::from(authored.contains(r#""format_version": "1.26.70""#));
    rewrites.as_authored += usize::from(found.iter().all(|(path, _)| path == "/format_version"));
    // A rewrite with a finding is never silent.
    let with_finding = (
        rewrites.clamped,
        rewrites.local_space,
        rewrites.curve_left_out,
    );
    assert!(with_finding == before || warnings > 0, "{what}");
    let curves = document.curves.iter().flat_map(|curves| curves.values());
    for curve in curves {
        if let Curve::Simple(curve) = curve {
            rewrites.curve_nodes_as_written += usize::from(!curve.has_valid_node_count());
        }
    }
}

/// Six thousand generated documents over the forms of every member of every component,
/// valid and not, in both eras, each written plainly and with comments, members written
/// twice and escaped keys: the two texts load alike (the same value and findings, or both
/// rejected), and each one that loads writes text that loads again, without an error, to an
/// equal value, and writes the same text again; or its write is refused with a path.
#[test]
fn every_generated_document_that_loads_writes_text_that_loads_back_equal() {
    let mut rng = Rng {
        state: 0x9E37_79B9_7F4A_7C15,
        clean: false,
        decorate: false,
        style: 0xD1B5_4A32_D192_ED03,
    };
    let cx = context();
    let (mut loaded_count, mut rejected, mut refused, mut legacy, mut warned) = (0, 0, 0, 0, 0);
    let mut decorated_count = 0;
    let mut rewrites = Rewrites::default();
    for case in 0..6000 {
        // The same content twice: plain, then decorated.
        let state = rng.state;
        rng.decorate = false;
        let plain = generated(&mut rng);
        rng.state = state;
        rng.decorate = true;
        let text = generated(&mut rng);
        decorated_count += usize::from(text != plain);
        let (plain_loaded, loaded) = (load(&plain, &cx), load(&text, &cx));
        match (&plain_loaded, &loaded) {
            (Ok(plain_loaded), Ok(loaded)) => {
                assert_eq!(
                    loaded.value(),
                    plain_loaded.value(),
                    "case {case}\n{plain}\n{text}"
                );
                assert_eq!(
                    texts(loaded.diagnostics()),
                    texts(plain_loaded.diagnostics()),
                    "case {case}\n{plain}\n{text}"
                );
            }
            (Err(plain_rejected), Err(rejected)) => assert_eq!(
                texts(&rejected.diagnostics),
                texts(&plain_rejected.diagnostics),
                "case {case}\n{plain}\n{text}"
            ),
            _ => panic!("case {case}: one text loads and the other does not\n{plain}\n{text}"),
        }
        let Ok(document) = loaded else {
            rejected += 1;
            continue;
        };
        loaded_count += 1;
        // A 1.10.0 document is written upgraded; the later slices read what they write.
        let from_legacy = document.version().parsed_as == known::V1_10_0;
        legacy += usize::from(from_legacy);
        warned += usize::from(!findings(document.diagnostics()).is_empty());
        match document.to_json() {
            Ok(rewritten) => {
                if !from_legacy {
                    let warnings = findings(document.diagnostics()).len();
                    compare_as_authored(&mut rewrites, &plain, &document, &rewritten, warnings);
                }
                let again = load(&rewritten, &cx).unwrap_or_else(|rejected| {
                    panic!(
                        "case {case}: the text written does not load\n{text}\n{rewritten}\n{:#?}",
                        texts(&rejected.diagnostics)
                    )
                });
                assert_eq!(error_count(again.diagnostics()), 0, "case {case}");
                assert_eq!(
                    again.value(),
                    document.value(),
                    "case {case}\n{text}\n{rewritten}"
                );
                assert_eq!(again.to_json().unwrap(), rewritten, "case {case}");
            }
            Err(EncodeError::NotRepresentable { at, .. }) => {
                assert!(
                    !at.is_empty(),
                    "case {case}: a refusal without a path\n{text}"
                );
                refused += 1;
            }
            Err(other) => panic!("case {case}: {other:?}"),
        }
    }
    eprintln!(
        "generated: {loaded_count} loaded ({legacy} upgraded from 1.10.0, {warned} with findings), {rejected} rejected, {refused} refused by the writer, {decorated_count} decorated"
    );
    // Both eras, clean and with findings, and rejections; what loads has a text.
    let cereal = loaded_count - legacy;
    assert!(legacy > 1500, "{legacy}");
    // A 1.20.80 document with an unknown member or component is refused.
    assert!(cereal > 1000, "{cereal}");
    assert!(warned > 1000, "{warned}");
    assert!(rejected > 500, "{rejected}");
    assert!(decorated_count > 3000, "{decorated_count}");
    // As authored: every difference is a recorded rewrite, and each of them occurs.
    eprintln!("as authored: {rewrites:?}");
    assert_eq!(rewrites.compared, cereal);
    assert_eq!(rewrites.format_version, cereal - rewrites.already_newest);
    assert!(rewrites.as_authored > 300, "{rewrites:?}");
    assert!(rewrites.nearest_f32 > 100, "{rewrites:?}");
    assert!(rewrites.clamped > 100, "{rewrites:?}");
    assert!(rewrites.local_space > 20, "{rewrites:?}");
    assert!(rewrites.curve_left_out > 20, "{rewrites:?}");
    assert!(rewrites.curve_nodes_as_written > 100, "{rewrites:?}");
    assert_eq!(refused, 0);
}
