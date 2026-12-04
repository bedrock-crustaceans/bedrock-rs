//! Keyframed members of 1.26.20: their order, keys of one time, the keys that are no time, and
//! the cost of very many keys.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::test_cost::{assert_linear_timed_at, timed};
use bedrock_addon_family_fog::{FogSettings, Keyframed};

use crate::common::{
    EVERY_KEYED_MEMBER, count, density, doc, dropped, engine, find, latest, lines, loaded,
    max_density, pack, parse, rejected,
};

/// The keyframes of `max_density` beside `uniform`, `keys` the members of the object.
fn keyed_max_density(keys: &str) -> String {
    latest(&density(&format!(
        r#""uniform": true, "max_density": {{{keys}}}"#
    )))
}

const MAX_DENSITY: &str = "minecraft:fog_settings/volumetric/density/air/max_density";

/// Keys of one time in several positions and spellings.
const KEYS_OF_ONE_TIME: &str = r#""1": 0.1, "0": 0.2, "1.0": 0.3, "0.5": 0.4, "0.0": 0.5, "5e-1": 0.6, "2": 0.7, "0.50": 0.8, "00": 0.9"#;

#[test]
fn keyframes_load_on_engine_1_26_30_sorted_by_key() {
    let keyed = latest(&density(
        r#""uniform": true, "max_density": {"0.5": 0.1, "0.0": 0.02}"#,
    ));
    let document = loaded(parse(&keyed, &engine(1, 26, 30)));
    assert!(document.diagnostics().is_empty());
    assert_eq!(
        max_density(&document),
        Keyframed::from_pairs([(0.0, 0.02), (0.5, 0.1)])
    );
}

#[test]
fn every_keyed_member_loads_without_a_finding() {
    let document = loaded(parse(&latest(EVERY_KEYED_MEMBER), &pack()));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn two_keys_of_one_time_are_one_keyframe_the_later_standing() {
    let document = loaded(parse(
        &keyed_max_density(r#""0": 0.1, "0.5": 0.2, "0.0": 0.3"#),
        &pack(),
    ));
    assert_eq!(
        max_density(&document),
        Keyframed::from_pairs([(0.0, 0.3), (0.5, 0.2)])
    );
}

/// `-0` and `0` are one time: the later key stands whole, its value and its time as written,
/// and the earlier is noted as dropped.
#[test]
fn minus_zero_and_zero_are_one_keyframe_time() {
    for (keys, sign_negative, value, dropped_key) in [
        (r#""0": 0.1, "0.5": 0.2, "-0": 0.3"#, true, 0.3, "0"),
        (r#""-0": 0.1, "0.5": 0.2, "0": 0.3"#, false, 0.3, "-0"),
        (r#""-0.0": 0.1, "0.5": 0.2, "-0": 0.4"#, true, 0.4, "-0.0"),
    ] {
        let document = loaded(parse(&keyed_max_density(keys), &pack()));
        let Keyframed::Keys(times) = max_density(&document) else {
            panic!("a single value: {keys}");
        };
        assert_eq!(
            Keyframed::Keys(times.clone()),
            Keyframed::from_pairs([(0.0, value), (0.5, 0.2)]),
            "{keys}"
        );
        assert_eq!(times[0].time.is_sign_negative(), sign_negative, "{keys}");
        assert_eq!(
            dropped(document.diagnostics()),
            vec![format!("{MAX_DENSITY}/{dropped_key}")],
            "{keys}"
        );
    }
}

#[test]
fn equal_times_in_several_positions_merge_to_the_later_one() {
    let document = loaded(parse(&keyed_max_density(KEYS_OF_ONE_TIME), &pack()));
    assert_eq!(
        max_density(&document),
        Keyframed::from_pairs([(0.0, 0.9), (0.5, 0.8), (1.0, 0.3), (2.0, 0.7)])
    );
}

/// One finding per keyframe that does not stand, in the file's order; nothing else.
#[test]
fn each_keyframe_that_does_not_stand_is_noted_at_its_key_in_file_order() {
    let document = loaded(parse(&keyed_max_density(KEYS_OF_ONE_TIME), &pack()));
    assert_eq!(
        dropped(document.diagnostics()),
        ["1", "0", "0.5", "0.0", "5e-1"].map(|key| format!("{MAX_DENSITY}/{key}"))
    );
    assert_eq!(document.diagnostics().iter().count(), 5);
}

#[test]
fn a_dropped_keyframe_is_noted_at_the_span_of_its_value() {
    let text = keyed_max_density(KEYS_OF_ONE_TIME);
    let document = loaded(parse(&text, &pack()));
    let finding = find(document.diagnostics(), "core/dropped_field", Severity::Info).unwrap();
    let span = finding.location.span.unwrap();
    let start = usize::try_from(span.offset).unwrap();
    assert_eq!(
        &text[start..start + usize::try_from(span.len).unwrap()],
        "0.1"
    );
}

#[test]
fn keyframes_of_different_times_drop_nothing() {
    let document = loaded(parse(
        &keyed_max_density(r#""0": 0.1, "0.5": 0.2"#),
        &pack(),
    ));
    assert!(document.diagnostics().is_empty());
}

/// Rust's float parser reads `nan`, `inf` and `infinity`, and an overflow as infinite: none of
/// them is a keyframe time.
#[test]
fn a_keyframe_key_that_is_no_finite_number_is_refused_at_the_key() {
    for key in [
        "nan", "NaN", "-nan", "inf", "-inf", "infinity", "1e39", "", "a", "noon",
    ] {
        let d = rejected(parse(
            &keyed_max_density(&format!(r#""{key}": 0.1"#)),
            &pack(),
        ));
        assert_eq!(
            count(&d, "core/invalid_value", Severity::Error),
            1,
            "{key}: {:?}",
            lines(&d)
        );
        let at = find(&d, "core/invalid_value", Severity::Error).unwrap();
        assert_eq!(
            at.location.json_path.to_string(),
            format!("{MAX_DENSITY}/{key}"),
            "{key}"
        );
    }
}

/// A document whose `max_density` has `n` keyframes at the times `n - 1` down to 0.
fn many_keyframes(n: usize) -> String {
    let mut keys = String::new();
    for time in (0..n).rev() {
        write!(keys, r#""{time}": 0.5,"#).unwrap();
    }
    keys.pop();
    doc(
        "1.26.20",
        &density(&format!(r#""uniform": true, "max_density": {{{keys}}}"#)),
    )
}

/// A document whose two height members have `n` keyframes each, at the same times.
fn many_keyed_heights(n: usize) -> String {
    let mut zero = String::new();
    let mut max = String::new();
    for time in (0..n).rev() {
        write!(zero, r#""{time}": 100,"#).unwrap();
        write!(max, r#""{time}": 50,"#).unwrap();
    }
    zero.pop();
    max.pop();
    doc(
        "1.26.20",
        &density(&format!(
            r#""max_density": 0.5, "zero_density_height": {{{zero}}}, "max_density_height": {{{max}}}"#
        )),
    )
}

/// Requires a load of `build(20 000)` to take under eight times a load of `build(5 000)`,
/// by the crate's one protocol: four times the keys are four times the time when
/// linear and sixteen times when quadratic. The text is built before the clock starts and the
/// document is checked after it stops.
#[track_caller]
fn near_linear(what: &str, build: impl Fn(usize) -> String, check: impl Fn(&FogSettings, usize)) {
    assert_linear_timed_at(what, 5_000, |n| {
        let text = build(n);
        let (document, took) = timed(|| loaded(parse(&text, &pack())));
        check(&document, n);
        took
    });
}

#[test]
fn many_keyframes_of_one_member_are_read_in_near_linear_time() {
    near_linear("keyframes of one member", many_keyframes, |document, n| {
        let Keyframed::Keys(keys) = max_density(document) else {
            panic!("a single value");
        };
        assert_eq!(keys.len(), n);
        assert_eq!(keys.first().map(|key| key.time), Some(0.0));
        assert!(keys.windows(2).all(|pair| pair[0].time < pair[1].time));
    });
}

#[test]
fn many_keyframes_of_both_heights_are_compared_in_near_linear_time() {
    near_linear("keyframes of both heights", many_keyed_heights, |_, _| {});
}
