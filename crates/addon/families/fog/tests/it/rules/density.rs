//! The rules of a volumetric density: a uniform density has no heights, any other needs both,
//! and the zero height is not below the max height, keyframed or not.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};

use crate::common::{
    MAX_HEIGHT_REQUIRED, UNIFORM_HEIGHTS, ZERO_BELOW_MAX, ZERO_HEIGHT_REQUIRED, count, density,
    doc, expect, expect_at, latest, lines, loaded, pack, parse, refused, rejected,
};

const AIR_DENSITY: &str = "minecraft:fog_settings/volumetric/density/air";

#[test]
fn a_uniform_density_with_a_height_is_refused_with_that_finding_alone() {
    for heights in [
        r#""max_density_height": 20, "zero_density_height": 10"#,
        r#""max_density_height": 20"#,
        r#""zero_density_height": 10"#,
    ] {
        let d = rejected(parse(
            &latest(&density(&format!(r#""uniform": true, {heights}"#))),
            &pack(),
        ));
        expect_at(
            &d,
            "fog/uniform_heights",
            Severity::Error,
            UNIFORM_HEIGHTS,
            AIR_DENSITY,
        );
        // The rule returns before the height rules, also with zero below max.
        assert_eq!(
            count(&d, "fog/uniform_heights", Severity::Error),
            1,
            "{:?}",
            lines(&d)
        );
        refused(&d);
    }
}

#[test]
fn a_uniform_density_without_heights_loads() {
    let document = loaded(parse(&latest(&density(r#""uniform": true"#)), &pack()));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_density_that_is_not_uniform_needs_both_heights() {
    for members in [
        r#""max_density": 0.1"#,
        r#""max_density": 0.1, "uniform": false"#,
    ] {
        let d = rejected(parse(&latest(&density(members)), &pack()));
        expect(
            &d,
            "fog/max_height_required",
            Severity::Error,
            MAX_HEIGHT_REQUIRED,
        );
        expect(
            &d,
            "fog/zero_height_required",
            Severity::Error,
            ZERO_HEIGHT_REQUIRED,
        );
        assert_eq!(
            count(&d, "fog/max_height_required", Severity::Error)
                + count(&d, "fog/zero_height_required", Severity::Error),
            2
        );
        refused(&d);
    }
}

/// The codes of the fog rules `d` holds, the closing line left out.
fn fog_rules(d: &Diagnostics) -> Vec<&'static str> {
    d.iter()
        .map(|f| f.code.id())
        .filter(|id| id.starts_with("fog/") && *id != "fog/failed_to_validate")
        .collect()
}

#[test]
fn a_density_with_one_height_misses_the_other() {
    let d = rejected(parse(
        &latest(&density(r#""max_density_height": 5"#)),
        &pack(),
    ));
    assert_eq!(
        fog_rules(&d),
        ["fog/zero_height_required"],
        "{:?}",
        lines(&d)
    );
    expect(
        &d,
        "fog/zero_height_required",
        Severity::Error,
        ZERO_HEIGHT_REQUIRED,
    );
    let d = rejected(parse(
        &latest(&density(r#""zero_density_height": 5"#)),
        &pack(),
    ));
    assert_eq!(
        fog_rules(&d),
        ["fog/max_height_required"],
        "{:?}",
        lines(&d)
    );
    expect(
        &d,
        "fog/max_height_required",
        Severity::Error,
        MAX_HEIGHT_REQUIRED,
    );
}

#[test]
fn every_density_setting_needs_its_heights() {
    for entry in ["weather", "water", "lava", "lava_resistance"] {
        let members =
            format!(r#""volumetric": {{"density": {{"{entry}": {{"max_density": 0.1}}}}}}"#);
        let d = rejected(parse(&latest(&members), &pack()));
        expect_at(
            &d,
            "fog/max_height_required",
            Severity::Error,
            MAX_HEIGHT_REQUIRED,
            &format!("minecraft:fog_settings/volumetric/density/{entry}"),
        );
    }
}

#[test]
fn a_zero_density_height_below_the_max_is_refused() {
    let d = rejected(parse(
        &latest(&density(
            r#""zero_density_height": 10, "max_density_height": 20"#,
        )),
        &pack(),
    ));
    expect(&d, "fog/zero_below_max", Severity::Error, ZERO_BELOW_MAX);
    assert_eq!(count(&d, "fog/zero_below_max", Severity::Error), 1);
    refused(&d);
}

#[test]
fn a_zero_density_height_at_or_above_the_max_passes() {
    for heights in [
        r#""zero_density_height": 20, "max_density_height": 20"#,
        r#""zero_density_height": 21, "max_density_height": 20"#,
    ] {
        let document = loaded(parse(&latest(&density(heights)), &pack()));
        assert!(document.diagnostics().is_empty(), "{heights}");
    }
}

/// Keyframed heights are compared at the times both have, and a single value against every
/// keyframe of the other; a time only one of them has is not compared.
#[test]
fn keyframed_heights_are_compared_at_equal_times() {
    for (heights, ok) in [
        (
            r#""zero_density_height": {"0": 10, "0.5": 30}, "max_density_height": {"0": 5, "0.5": 30}"#,
            true,
        ),
        (
            r#""zero_density_height": {"0": 10, "0.5": 30}, "max_density_height": {"0": 5, "0.5": 31}"#,
            false,
        ),
        (
            r#""zero_density_height": 10, "max_density_height": {"0": 5, "0.5": 11}"#,
            false,
        ),
        (
            r#""zero_density_height": {"0": 10, "0.5": 4}, "max_density_height": 5"#,
            false,
        ),
        (
            r#""zero_density_height": {"0": 10}, "max_density_height": {"0.5": 50}"#,
            true,
        ),
    ] {
        let result = parse(&latest(&density(heights)), &pack());
        assert_eq!(result.is_ok(), ok, "{heights}");
        if let Err(rejected) = result {
            expect(
                &rejected.diagnostics,
                "fog/zero_below_max",
                Severity::Error,
                ZERO_BELOW_MAX,
            );
        }
    }
}

/// `-0` and `0` are one time: the heights at them are a pair the rule checks.
#[test]
fn heights_keyed_at_minus_zero_and_zero_are_compared() {
    let heights = r#""zero_density_height": {"0": 10}, "max_density_height": {"-0": 50}"#;
    let d = rejected(parse(&latest(&density(heights)), &pack()));
    expect(&d, "fog/zero_below_max", Severity::Error, ZERO_BELOW_MAX);
    let heights = r#""zero_density_height": {"-0": 10}, "max_density_height": {"0": 5}"#;
    loaded(parse(&latest(&density(heights)), &pack()));
}

/// The height rules are rules of the older schemas too: the density setting's validation logs
/// them at level 3 and fails, so the file is refused.
#[test]
fn a_density_without_its_heights_is_refused_at_the_setting_below_1_26_20() {
    let d = rejected(parse(
        &doc("1.21.90", &density(r#""max_density": 0.1"#)),
        &pack(),
    ));
    expect(
        &d,
        "fog/max_height_required",
        Severity::Error,
        MAX_HEIGHT_REQUIRED,
    );
    expect(
        &d,
        "fog/zero_height_required",
        Severity::Error,
        ZERO_HEIGHT_REQUIRED,
    );
    assert_eq!(
        d.iter()
            .filter(|f| {
                matches!(
                    f.code.id(),
                    "fog/max_height_required" | "fog/zero_height_required"
                )
            })
            .map(|f| f.location.json_path.to_string())
            .collect::<Vec<_>>(),
        [AIR_DENSITY, AIR_DENSITY]
    );
    refused(&d);
}

#[test]
fn a_uniform_density_with_both_heights_is_refused_below_1_26_20() {
    let d = rejected(parse(
        &doc(
            "1.21.90",
            &density(
                r#""max_density": 0.1, "uniform": true, "max_density_height": 10, "zero_density_height": 5"#,
            ),
        ),
        &pack(),
    ));
    expect(&d, "fog/uniform_heights", Severity::Error, UNIFORM_HEIGHTS);
    refused(&d);
}

/// The rule is the typed node's own in every era: a file that breaks it is refused whatever its
/// format version.
#[test]
fn a_density_without_its_heights_is_refused_in_every_era() {
    let members = density(r#""max_density": 0.1"#);
    for version in ["1.16.100", "1.21.90", "1.26.20"] {
        let d = rejected(parse(&doc(version, &members), &pack()));
        expect_at(
            &d,
            "fog/max_height_required",
            Severity::Error,
            MAX_HEIGHT_REQUIRED,
            AIR_DENSITY,
        );
        refused(&d);
    }
}

#[test]
fn a_uniform_density_with_a_height_is_refused_in_every_era() {
    let members = density(r#""max_density": 0.1, "uniform": true, "max_density_height": 10"#);
    for version in ["1.16.100", "1.21.90", "1.26.20"] {
        let d = rejected(parse(&doc(version, &members), &pack()));
        expect_at(
            &d,
            "fog/uniform_heights",
            Severity::Error,
            UNIFORM_HEIGHTS,
            AIR_DENSITY,
        );
        refused(&d);
    }
}
