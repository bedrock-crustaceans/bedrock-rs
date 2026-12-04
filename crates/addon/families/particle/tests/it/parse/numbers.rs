//! Numbers: one rule for every number of the family, in a Molang member and in a plain float,
//! in both eras.

use bedrock_addon_core::molang::Molang;
use bedrock_addon_family_particle::Curve;
use bedrock_addon_family_particle::component::{
    EmitterShapeSphere, ParticleKillPlane, ParticleMotionCollision,
};

use crate::common::{
    CEREAL, COMPONENTS, LEGACY, at, beyond_f32, effect, effect_with, findings, found, loaded,
    number, refusals, rejected, texts, written,
};

/// A number beyond `f32` is read as the largest finite float of its sign, never infinity, and
/// noted with an information, in a Molang member and in a plain float, in both eras. The game
/// has no line for it; the note is ours (the settings precedent).
#[test]
fn a_number_beyond_f32_is_the_largest_finite_float_with_an_info() {
    for version in [LEGACY, CEREAL] {
        let effect = loaded(&beyond_f32(version));
        let at = |rest: &str| format!("Info {COMPONENTS}/{rest} core/invalid_value: invalid value");
        assert_eq!(
            findings(effect.diagnostics()),
            [
                at("minecraft:emitter_shape_sphere/radius"),
                at("minecraft:particle_kill_plane/1"),
                at("minecraft:particle_kill_plane/3"),
                at("minecraft:particle_motion_collision/collision_drag"),
            ],
            "{version}"
        );
        let sphere = effect.components.get::<EmitterShapeSphere>().unwrap();
        assert_eq!(sphere.radius, Some(Molang::Const(f32::MAX)));
        let plane = effect.components.get::<ParticleKillPlane>().unwrap();
        assert_eq!(plane.0, [0.0, f32::MIN, 0.0, f32::MAX]);
        let collision = effect.components.get::<ParticleMotionCollision>().unwrap();
        assert_eq!(collision.collision_drag, Some(f32::MIN));
    }
}

/// A number no double holds refuses the document, as the game's JSON parser does.
#[test]
fn a_number_no_double_holds_refuses_the_document() {
    for version in [LEGACY, CEREAL] {
        let refused = rejected(&effect(
            version,
            r#""minecraft:particle_kill_plane": [0, 1e999, 0, 1]"#,
        ));
        assert_eq!(
            texts(&refused),
            [
                "Error  core/document_json: Failed to parse the Minecraft Document JSON: Number too big to be stored in double."
            ],
            "{version}"
        );
    }
}

#[test]
fn the_largest_finite_float_is_read_without_a_finding() {
    let exact = effect(
        CEREAL,
        r#""minecraft:emitter_shape_sphere": {"radius": 3.4028235e38}"#,
    );
    assert_eq!(found(&exact), [] as [&str; 0]);
}

/// An integer literal too long for 64 bits is the float it spells, in a plain float member as
/// in a Molang one and as `1e20` is, in both eras; written and read again it is the same
/// value.
#[test]
fn an_integer_literal_beyond_64_bits_is_read_as_the_float_it_spells() {
    for (literal, value) in [
        ("100000000000000000000", 1e20_f32),
        ("18446744073709551616", 18_446_744_073_709_551_616.0),
        ("-9223372036854775809", -9_223_372_036_854_775_809.0),
        ("18446744073709551615", 18_446_744_073_709_551_615.0),
        ("-9223372036854775808", -9_223_372_036_854_775_808.0),
        ("1e20", 1e20),
        ("100000000000000000000.0", 1e20),
    ] {
        for version in [LEGACY, CEREAL] {
            let effect = loaded(&effect_with(
                version,
                &format!(
                    r#""curves": {{"variable.c": {{"type": "bezier_chain", "input": {literal}, "nodes": {{"0.0": {{"value": {literal}, "slope": 0}}}}}}}}, "events": {{"e": {{"randomize": [{{"weight": {}}}]}}}}"#,
                    literal.trim_start_matches('-')
                ),
            ));
            assert_eq!(
                findings(effect.diagnostics()),
                [] as [&str; 0],
                "{literal} at {version}"
            );
            let Some(Curve::BezierChain(curve)) = effect.curves.as_ref().unwrap().get("variable.c")
            else {
                panic!("{literal} at {version}: no chain");
            };
            // A Molang member, a plain float in an object, and one read directly.
            assert_eq!(curve.input, number(value), "{literal} at {version}");
            assert_eq!(
                curve.nodes["0.0"].value,
                Some(value),
                "{literal} at {version}"
            );
            let options = effect.events.as_ref().unwrap()["e"]
                .randomize
                .as_ref()
                .unwrap();
            assert_eq!(options[0].weight, value.abs(), "{literal} at {version}");
            // A fixed array of floats and a member of a component.
            let effect = loaded(&crate::common::effect(
                version,
                &format!(
                    r#""minecraft:particle_kill_plane": [0, {literal}, 0, 1], "minecraft:particle_motion_collision": {{"collision_radius": 0.1, "collision_drag": {literal}}}"#
                ),
            ));
            assert_eq!(
                findings(effect.diagnostics()),
                [] as [&str; 0],
                "{literal} at {version}"
            );
            let plane = effect.components.get::<ParticleKillPlane>().unwrap();
            assert_eq!(plane.0, [0.0, value, 0.0, 1.0], "{literal} at {version}");
            let collision = effect.components.get::<ParticleMotionCollision>().unwrap();
            assert_eq!(
                collision.collision_drag,
                Some(value),
                "{literal} at {version}"
            );
            // Written and read again: the same value.
            let again =
                loaded(&bedrock_addon_core::document::Content::to_json(effect.value()).unwrap());
            assert_eq!(again.value(), effect.value(), "{literal} at {version}");
        }
    }
}

/// Beyond `f32` an integer literal is what `1e39` is: the largest finite float, noted. 128 bits
/// are just past the largest float; a literal longer than that, and one no double holds, are
/// read the same way.
#[test]
fn an_integer_literal_beyond_f32_is_the_largest_finite_float_with_an_info() {
    for (huge, version) in [u128::MAX.to_string(), "9".repeat(40)]
        .iter()
        .flat_map(|huge| [(huge, LEGACY), (huge, CEREAL)])
    {
        let effect = loaded(&crate::common::effect(
            version,
            &format!(r#""minecraft:particle_kill_plane": [0, {huge}, 0, 1]"#),
        ));
        assert_eq!(
            findings(effect.diagnostics()),
            [format!(
                "Info {COMPONENTS}/minecraft:particle_kill_plane/1 core/invalid_value: invalid value"
            )],
            "{version}"
        );
        let plane = effect.components.get::<ParticleKillPlane>().unwrap();
        assert_eq!(plane.0, [0.0, f32::MAX, 0.0, 1.0], "{version}");
    }
}

/// In a member the family does not know, a wide integer is told with the member and not kept
/// in a legacy document; from 1.20.80 the member refuses the document.
#[test]
fn a_wide_integer_in_an_unknown_member_goes_with_the_member() {
    for version in [LEGACY, CEREAL] {
        let unknown_text = effect_with(version, r#""x": 100000000000000000000"#);
        if version == CEREAL {
            assert_eq!(
                refusals(&unknown_text),
                [("particle_effect/x".to_owned(), "core/unrecognized_field")]
            );
            continue;
        }
        let unknown = loaded(&unknown_text);
        assert_eq!(
            findings(unknown.diagnostics()),
            ["Info particle_effect/x core/unrecognized_field: unrecognized field"]
        );
        assert_eq!(at(&written(&unknown), "particle_effect/x"), None);
    }
}

/// Only a number token is a number: a run of digits as long as a wide integer in the key, the
/// string or a comment of members the family does not know stays what it is, beside a literal
/// that is read as its float, as the crate's JSON reader reads it. The legacy era tells the
/// three unknown members and keeps none; from 1.20.80 they refuse the document.
#[test]
fn a_run_of_digits_in_an_unknown_key_a_string_or_a_comment_is_no_number() {
    const DIGITS: &str = "100000000000000000000";
    for version in [LEGACY, CEREAL] {
        let text = effect_with(
            version,
            &format!(
                "\"{DIGITS}\": \"{DIGITS}\", /* {DIGITS} */ \"escaped\": \"a\\\"{DIGITS}\", // {DIGITS}\n \"x\": {DIGITS}"
            ),
        );
        if version == CEREAL {
            assert_eq!(
                refusals(&text),
                [
                    (
                        format!("particle_effect/{DIGITS}"),
                        "core/unrecognized_field"
                    ),
                    (
                        "particle_effect/escaped".to_owned(),
                        "core/unrecognized_field"
                    ),
                    ("particle_effect/x".to_owned(), "core/unrecognized_field"),
                ]
            );
            continue;
        }
        let effect = loaded(&text);
        assert_eq!(
            findings(effect.diagnostics()),
            [
                format!(
                    "Info particle_effect/{DIGITS} core/unrecognized_field: unrecognized field"
                ),
                "Info particle_effect/escaped core/unrecognized_field: unrecognized field"
                    .to_owned(),
                "Info particle_effect/x core/unrecognized_field: unrecognized field".to_owned(),
            ],
            "{version}"
        );
        assert!(effect.extra.is_empty());
    }
}

/// A run of digits too long for 64 bits that is no number token stays what it is: a curve's
/// name and Molang string, an event's name, log and sound, a comment, and a string of a member
/// the family does not know, in both eras, as read and as written back.
#[test]
fn a_run_of_digits_naming_a_curve_or_an_event_is_no_number() {
    const DIGITS: &str = "100000000000000000000";
    for version in [LEGACY, CEREAL] {
        // Two unknown members in the legacy era: told and not kept; at 1.20.80 they
        // would refuse the document, so it has none.
        let unknown = if version == LEGACY {
            format!(
                r#", "{DIGITS}": "{DIGITS}", "unknown": {{"text": "a \" {DIGITS}", "{DIGITS}": [{DIGITS}]}}"#
            )
        } else {
            String::new()
        };
        let text = effect_with(
            version,
            &format!(
                r#"// {DIGITS}
                "curves": {{"{DIGITS}": {{"type": "linear", "input": "{DIGITS}", "nodes": [0, 1]}}}},
                /* {DIGITS} */ "events": {{"{DIGITS}": {{"log": "{DIGITS}", "sound_effect": {{"event_name": "-{DIGITS}"}}}}}}{unknown}"#
            ),
        );
        let effect = loaded(&text);
        let Some(Curve::Simple(curve)) = effect.curves.as_ref().unwrap().get(DIGITS) else {
            panic!("{version}: no curve named by the digits");
        };
        // A Molang string of the digits, not a constant.
        assert_eq!(
            curve
                .input
                .source()
                .map(bedrock_addon_core::molang::MolangSource::as_str),
            Some(DIGITS),
            "{version}"
        );
        let event = &effect.events.as_ref().unwrap()[DIGITS];
        assert_eq!(event.log(), DIGITS, "{version}");
        let sound = event.sound_effect.as_ref().unwrap();
        assert_eq!(sound.event_name, format!("-{DIGITS}"), "{version}");
        // Written back: the strings are strings; the unknown members are gone.
        let written = written(&effect);
        let at = |pointer: &str| at(&written, &format!("particle_effect/{pointer}"));
        assert_eq!(
            at(&format!("events/{DIGITS}/log"))
                .and_then(|value| value.as_str())
                .map(std::borrow::ToOwned::to_owned)
                .as_deref(),
            Some(DIGITS),
            "{version}"
        );
        assert_eq!(at(DIGITS), None, "{version}");
        assert_eq!(at("unknown"), None, "{version}");
    }
}
