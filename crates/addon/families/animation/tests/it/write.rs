//! Writing an animation file back: round trips, the written member names and the file's
//! default path.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::document::Placed;
use bedrock_addon_core::pack_identity::PackPath;

use crate::common::{anim, animation, bp, clean, fixture, loaded, round_trip, rp};

#[test]
fn an_animation_of_every_member_kind_round_trips() {
    let cx = bp(1, 16, 0);
    let text = anim(
        r#"{"loop": "hold_on_last_frame", "blend_weight": 0.1, "bones": {"b": {"relative_to": {"rotation": "entity"}, "rotation": [{"y": 1}, 0, "q.life_time"], "scale": 2}},
           "particle_effects": {"0.0": [{"effect": "x", "pre_effect_script": "v.x = 1;"}]}, "sound_effects": {}, "animation_length": 0.3}"#,
    );
    let document = loaded(animation(&text, &cx));
    round_trip(&document, |t| animation(t, &cx));
}

/// The copied vanilla files (`resource_pack/animations/`) round-trip at the value level:
/// written, read again strictly, equal, and written identically again.
#[test]
fn the_vanilla_squid_and_bee_round_trip() {
    let cx = rp(1, 21, 0);
    for name in ["squid.animation.json", "bee.animation.json"] {
        let document = loaded(animation(&fixture(name), &cx));
        clean(document.diagnostics());
        round_trip(&document, |text| animation(text, &cx));
    }
}

/// A number beyond `f32` read as the largest finite float is written as that float, and reads
/// back equal without the info.
#[test]
fn a_clamped_molang_number_is_written_as_read_and_reads_back_without_the_info() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"anim_time_update": 1e39, "blend_weight": -1e999, "bones": {"b": {"scale": [1, 1e39, 2]}}}}}"#;
    let document = loaded(animation(text, &rp(1, 21, 0)));
    let written = document.to_json().unwrap();
    let again = loaded(animation(&written, &rp(1, 21, 0)));
    assert_eq!(again.value(), document.value(), "{written}");
    assert!(
        !again
            .diagnostics()
            .iter()
            .any(|f| f.kind() == Kind::InvalidValue && f.severity == Severity::Info)
    );
}

/// A declared member spelled in another case is written back in its declared case; pattern
/// keys (identifiers, bones, time keys, axes) keep their spelling.
#[test]
fn declared_member_names_are_written_in_their_declared_case() {
    let text = r#"{"FORMAT_VERSION": "1.8.0", "Animations": {"Animation.Foo": {"Loop": true, "Bones": {"Head": {"Rotation": [{"X": 1}, 0, 0]}}}}}"#;
    let document = loaded(animation(text, &rp(1, 21, 0)));
    let written = document.to_json().unwrap();
    for canonical in [
        "\"format_version\"",
        "\"animations\"",
        "\"loop\"",
        "\"bones\"",
        "\"rotation\"",
    ] {
        assert!(written.contains(canonical), "{canonical} in {written}");
    }
    for kept in ["\"Animation.Foo\"", "\"Head\"", "\"X\""] {
        assert!(written.contains(kept), "{kept} in {written}");
    }
}

#[test]
fn the_default_path_is_named_for_the_first_animation() {
    let document = loaded(animation(&anim("{}"), &bp(1, 16, 0)));
    assert_eq!(
        document.default_path(),
        PackPath::from_static("animations/x.json")
    );
}
