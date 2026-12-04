//! Writing a fog back: round trips, what is and is not written, the shape of each era, where a
//! definition is placed, and the documents the writer refuses.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::FogId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_fog::{FogSettings, Keyframed};
use bedrock_addon_json::{EncodeError, Unrepresentable};

use crate::common::{
    AIR, EVERY_KEYED_MEMBER, air, as_written, base_game, default_fog, density, doc, engine,
    era_documents, fixture, ice_caves, latest, legacy_colours_of_four_elements, lines, loaded,
    max_density, pack, parse, render_range_warned_at, round_trip, rp, transition_on,
    unknown_members_everywhere,
};
use crate::generate::{self, Rng};

/// The documents of the parse and upgrade tests that are written back, each with the context
/// it is read in.
fn written_back() -> Vec<(&'static str, String, LoadContext)> {
    let keyed = |keys: &str| {
        latest(&density(&format!(
            r#""uniform": true, "max_density": {{{keys}}}"#
        )))
    };
    vec![
        (
            "unknown members everywhere",
            unknown_members_everywhere(),
            pack(),
        ),
        (
            "a member named extra",
            latest(r#""extra": {"deep": true}"#),
            pack(),
        ),
        (
            "an integer colour array",
            latest(&air(r#""fog_color": [255, 128, 0]"#)),
            pack(),
        ),
        (
            "coefficients outside 0 to 1",
            latest(
                r##""volumetric": {"media_coefficients": {"air": {"scattering": [1.5, -0.2, 0.5], "absorption": "#FF8000"}}}"##,
            ),
            pack(),
        ),
        (
            "a transition on air",
            latest(&air(
                r#""fog_start": 0, "transition_fog": {"min_percent": 0.5}"#,
            )),
            pack(),
        ),
        (
            "a partial distance setting",
            latest(&air(r##""fog_color": "#FF0000""##)),
            pack(),
        ),
        (
            "keyframes on engine 1.26.30",
            keyed(r#""0.5": 0.1, "0.0": 0.02"#),
            engine(1, 26, 30),
        ),
        ("every keyed member", latest(EVERY_KEYED_MEMBER), pack()),
        (
            "two keys of one time",
            keyed(r#""0": 0.1, "0.5": 0.2, "0.0": 0.3"#),
            pack(),
        ),
        (
            "-0 after 0",
            keyed(r#""0": 0.1, "0.5": 0.2, "-0": 0.3"#),
            pack(),
        ),
        (
            "0 after -0",
            keyed(r#""-0": 0.1, "0.5": 0.2, "0": 0.3"#),
            pack(),
        ),
        (
            "-0 after -0.0",
            keyed(r#""-0.0": 0.1, "0.5": 0.2, "-0": 0.4"#),
            pack(),
        ),
        ("the vanilla default fog", default_fog(), base_game()),
        ("the vanilla ice caves fog", ice_caves(), base_game()),
        (
            "a 1.21.90 document with every member",
            fixture("upgrade_from_1_21_90.before.json"),
            pack(),
        ),
    ]
}

#[test]
fn every_document_read_round_trips() {
    for (what, text, cx) in written_back() {
        let document = parse(&text, &cx)
            .unwrap_or_else(|rejected| panic!("{what}: {:?}", lines(&rejected.diagnostics)));
        round_trip(&document, |t| parse(t, &cx));
    }
}

#[test]
fn unknown_members_at_every_level_are_written_back() {
    let document = loaded(parse(&unknown_members_everywhere(), &pack()));
    let text = document.to_json().unwrap();
    for member in [
        "\"a\": 1",
        "\"c\": 3",
        "\"f\": 6",
        "\"i\": 9",
        "\"k\": 11",
        "\"m\": 13",
        "\"y\": \"z\"",
    ] {
        assert!(text.contains(member), "{member}: {text}");
    }
}

#[test]
fn the_members_a_distance_setting_leaves_out_are_not_written() {
    let document = loaded(parse(&latest(&air(r##""fog_color": "#FF0000""##)), &pack()));
    let text = document.to_json().unwrap();
    assert!(
        !text.contains("fog_start") && !text.contains("render_distance_type"),
        "{text}"
    );
}

#[test]
fn an_empty_water_setting_is_written_empty() {
    let document = loaded(parse(&latest(r#""distance": {"water": {}}"#), &pack()));
    assert!(document.to_json().unwrap().contains(r#""water": {}"#));
}

/// Written back in the spelling the newer parser takes.
#[test]
fn a_render_distance_type_read_in_any_case_is_written_in_lower_case() {
    for kind in ["Render", "FIXED"] {
        let text = doc(
            "1.21.90",
            &air(&AIR.replace("\"render\"", &format!("\"{kind}\""))),
        );
        let written = loaded(parse(&text, &pack())).to_json().unwrap();
        let lower = format!("\"{}\"", kind.to_lowercase());
        assert!(written.contains(&lower), "{kind}: {written}");
    }
}

#[test]
fn a_transition_dropped_by_the_upgrade_is_not_written() {
    for entry in ["air", "weather", "lava", "lava_resistance", "powder_snow"] {
        let document = loaded(parse(&transition_on(entry), &pack()));
        let text = document.to_json().unwrap();
        assert!(!text.contains("transition_fog"), "{text}");
    }
}

#[test]
fn an_element_of_a_legacy_colour_behind_the_third_is_not_written() {
    let fog = loaded(parse(&legacy_colours_of_four_elements(), &pack()));
    let written = fog.to_json().expect("the fog writes");
    assert!(
        !written.contains('9') && !written.contains('4'),
        "{written}"
    );
}

/// The document with `max_density` keyed at 0 and 0.5, its keyframes replaced by `keys`, as
/// written.
fn written_with_keys(keys: Vec<(f32, f32)>) -> Result<String, EncodeError> {
    let keyed = density(r#""uniform": true, "max_density": {"0": 0.1, "0.5": 0.2}"#);
    let document = loaded(parse(&latest(&keyed), &pack()));
    let mut settings = document.value().clone();
    let density = settings.volumetric.as_mut().unwrap().density.as_mut();
    density.unwrap().air.as_mut().unwrap().max_density = Some(Keyframed::from_pairs(keys));
    settings.to_json()
}

/// The reader keeps one keyframe per time, so only a caller can build a list that holds a time
/// twice. Written, the two would be one member, or (`-0` and `0`) two that read back as one:
/// the writer refuses the value at the second keyframe of the time.
#[test]
fn a_hand_built_keyframe_list_holding_one_time_twice_is_not_written() {
    let member = "minecraft:fog_settings/volumetric/density/air/max_density";
    for (keys, at) in [
        (vec![(0.0, 0.1), (0.5, 0.2), (0.5, 0.3)], "0.5"),
        (vec![(0.5, 0.2), (0.0, 0.1), (0.5, 0.2)], "0.5"),
        (vec![(0.0, 0.1), (-0.0, 0.2), (0.5, 0.3)], "-0"),
        (vec![(-0.0, 0.1), (0.25, 0.2), (0.0, 0.3)], "0"),
    ] {
        match written_with_keys(keys.clone()) {
            Err(EncodeError::NotRepresentable {
                at: found,
                what: Unrepresentable::Unsupported,
            }) => assert_eq!(found.to_string(), format!("{member}/{at}"), "{keys:?}"),
            other => panic!("{keys:?}: {other:?}"),
        }
    }
}

#[test]
fn a_hand_built_keyframe_list_of_distinct_times_is_written_and_reads_back() {
    let written = written_with_keys(vec![(0.0, 0.1), (0.25, 0.2), (0.5, 0.3)]).unwrap();
    let again = loaded(parse(&written, &pack()));
    assert_eq!(
        max_density(&again),
        Keyframed::from_pairs([(0.0, 0.1), (0.25, 0.2), (0.5, 0.3)])
    );
}

#[test]
fn a_1_16_100_document_written_in_its_own_shape_reads_back_as_itself() {
    let written = loaded(as_written(&default_fog(), &base_game()));
    let own = written.to_json().unwrap();
    assert_eq!(
        loaded(as_written(&own, &base_game())).value(),
        written.value()
    );
    assert_eq!(
        loaded(as_written(&own, &base_game())).to_json().unwrap(),
        own
    );
}

#[test]
fn each_era_s_document_is_written_at_its_own_format_version_and_reads_back() {
    for (version, members, _) in era_documents() {
        let written = loaded(as_written(&doc(version, &members), &pack()));
        let own = written.to_json().unwrap();
        assert!(
            own.contains(&format!("\"format_version\": \"{version}\"")),
            "{own}"
        );
        let again = loaded(as_written(&own, &pack()));
        assert_eq!(again.value(), written.value(), "{own}");
    }
}

#[test]
fn a_definition_is_placed_by_its_identifier() {
    for (identifier, path) in [
        (
            "minecraft:fog_bamboo_jungle",
            "fogs/minecraft_fog_bamboo_jungle.json",
        ),
        ("demo:fog", "fogs/demo_fog.json"),
        ("myfog", "fogs/myfog.json"),
    ] {
        assert_eq!(
            FogSettings::new(FogId::parse(identifier))
                .default_path()
                .as_str(),
            path
        );
    }
}

#[test]
fn a_new_definition_is_written_at_1_26_20_and_reads_back() {
    let fog = FogSettings::new(FogId::parse("demo:fog"));
    let text = fog.to_json().unwrap();
    let again = loaded(parse(&text, &pack()));
    assert_eq!(again.value(), &fog);
    assert!(text.contains("\"format_version\": \"1.26.20\""), "{text}");
}

/// A render-range finding is a warning, not a refusal: the document is written at 1.26.20 in
/// both eras and reads back.
#[test]
fn a_document_with_a_render_range_warning_is_written_at_1_26_20_and_reads_back() {
    for version in ["1.21.90", "1.26.20"] {
        let document = loaded(parse(&render_range_warned_at(version), &pack()));
        let text = document.to_json().unwrap();
        assert!(text.contains(r#""format_version": "1.26.20""#), "{text}");
        let again = loaded(parse(&text, &pack()));
        assert_eq!(again.value(), document.value());
    }
}

/// A few thousand documents built from the forms of every member at every version of the
/// chain: every one that loads either writes text that loads again to an equal value (and
/// writes the same text again), or is refused with `NotRepresentable` and a path.
#[test]
fn every_generated_document_that_loads_is_written_back_or_refused_with_a_path() {
    let mut rng = Rng(0x0F06_5EED);
    let contexts = [pack(), base_game(), engine(1, 26, 20)];
    let (mut loaded, mut upgraded, mut refused) = (0, 0, 0);
    for n in 0..6000 {
        let text = generate::document(&mut rng);
        let cx = &contexts[n % contexts.len()];
        let Ok(document) = parse(&text, cx) else {
            continue;
        };
        loaded += 1;
        upgraded += usize::from(document.version().upgraded);
        match document.to_json() {
            Ok(written) => {
                let again = parse(&written, cx).unwrap_or_else(|rejected| {
                    panic!(
                        "document {n} loads and is written as text that does not load:\n{text}\n{written}\n{:?}",
                        lines(&rejected.diagnostics)
                    )
                });
                assert_eq!(
                    again.value(),
                    document.value(),
                    "document {n}:\n{text}\n{written}"
                );
                assert_eq!(again.to_json().unwrap(), written, "document {n}:\n{text}");
                // The rules of the distance and density settings are every era's: nothing that
                // loads breaks one, so everything is written at 1.26.20.
                assert!(
                    written.contains(r#""format_version": "1.26.20""#),
                    "document {n}:\n{text}\n{written}"
                );
            }
            Err(EncodeError::NotRepresentable { at, .. }) => {
                refused += 1;
                assert!(
                    at.to_string().starts_with("minecraft:fog_settings/"),
                    "document {n} refused at `{at}`:\n{text}"
                );
            }
            Err(other) => panic!("document {n}: {other:?}\n{text}"),
        }
    }
    eprintln!(
        "generated fog documents: {loaded} of 6000 load ({upgraded} upgraded), {refused} refused"
    );
    // The generator is not vacuous: both eras load, and every document that loads has a
    // text.
    assert!(loaded > 1000, "{loaded}");
    assert!(upgraded > 300 && upgraded < loaded, "{upgraded}");
    assert_eq!(refused, 0);
}

/// What loading `text` in a resource pack of 1.21.0 tells (`code Severity at path`), and the
/// text the document is written as, on one line. The written text has to load.
#[track_caller]
fn loaded_and_written(text: &str) -> (Vec<String>, String) {
    let cx = rp(1, 21, 0);
    let document = loaded(parse(text, &cx));
    let told = document
        .diagnostics()
        .iter()
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    let written = document.to_json().expect("written");
    loaded(parse(&written, &cx));
    (
        told,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// A 1.16.100 fog whose `air` distance holds the members `members` and a colour, loaded and
/// written.
fn fog_with_air(members: &str) -> (Vec<String>, String) {
    loaded_and_written(&doc(
        "1.16.100",
        &air(&format!(r##"{members},"fog_color":"#ABD2FF""##)),
    ))
}

/// `render_distance_type` is matched in any case and held as the type: `RENDER` is written
/// `render`. The game reads both alike; the spelling of the file is noted.
#[test]
fn a_fog_distance_type_in_another_case_is_noted_at_the_member() {
    let member = "minecraft:fog_settings/distance/air/render_distance_type";
    let (found, written) =
        fog_with_air(r#""fog_start":0.5,"fog_end":1.0,"render_distance_type":"RENDER""#);
    assert_eq!(found, [format!("core/value_rewritten Info at {member}")]);
    assert!(
        written.contains(r#""render_distance_type": "render""#),
        "{written}"
    );
    let (found, _) =
        fog_with_air(r#""fog_start":0.5,"fog_end":1.0,"render_distance_type":"render""#);
    assert_eq!(found, [] as [&str; 0]);
}

/// The game holds these members as 32-bit floats. A number a float does not hold exactly as
/// written is written as the float: noted at the member. A number whose shortest float
/// spelling is the file's (`0.9`) says nothing.
#[test]
fn a_fog_number_a_float_does_not_hold_as_written_is_noted_at_the_member() {
    let air = "minecraft:fog_settings/distance/air";
    let (found, written) = fog_with_air(
        r#""fog_start":0.123456789012,"fog_end":16777217,"render_distance_type":"fixed""#,
    );
    assert_eq!(
        found,
        [
            format!("core/lossy_conversion Info at {air}/fog_end"),
            format!("core/lossy_conversion Info at {air}/fog_start"),
        ]
    );
    assert!(
        written.contains(r#""fog_start": 0.12345679"#)
            && written.contains(r#""fog_end": 16777216"#),
        "{written}"
    );
    let (found, _) =
        fog_with_air(r#""fog_start":0.9,"fog_end":16777216,"render_distance_type":"fixed""#);
    assert_eq!(found, [] as [&str; 0]);
}

/// A float written `-0.0` is held with its sign, and written with it: the text of a written
/// fog has the number the file had.
#[test]
fn a_negative_zero_is_written_with_its_sign() {
    let (_, written) =
        fog_with_air(r#""fog_start":-0.0,"fog_end":-0.0,"render_distance_type":"fixed""#);
    assert!(written.matches("-0.0").count() >= 2, "{written}");
}

/// The integer token `-0` is the integer zero: a float member takes it as it takes `1`, and it
/// is written `0`.
#[test]
fn an_integer_negative_zero_is_written_as_zero() {
    let (found, written) =
        fog_with_air(r#""fog_start":-0,"fog_end":-0,"render_distance_type":"fixed""#);
    assert_eq!(found, [] as [&str; 0]);
    assert!(!written.contains("-0"), "{written}");
}

/// The real tokens `-0.0` and `-0e0` are the negative zero and are written `-0.0`.
#[test]
fn a_real_negative_zero_in_either_spelling_is_written_with_its_sign() {
    let (found, written) =
        fog_with_air(r#""fog_start":-0.0,"fog_end":-0e0,"render_distance_type":"fixed""#);
    assert_eq!(found, [] as [&str; 0]);
    assert_eq!(written.matches("-0.0").count(), 2, "{written}");
}
