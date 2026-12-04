//! The client's own checks of a client biome and the findings its content log prints: the two
//! closing texts of a failed load, identifiers, colours, and the ranges and choices of the
//! components' members.

use bedrock_addon_core::diagnostic::{Kind, Severity};

use crate::common::{PATH, biome, context, errors, has, has_at, loads, one_error, rejected, texts};

/// Any failure of a struct's strict load is followed by vanilla's two closing texts; a document
/// that loads has neither.
#[test]
fn a_failed_strict_load_ends_with_vanilla_s_two_texts() {
    for version in ["1.21.40", "1.21.130"] {
        let found = rejected(
            &biome(version, "myns:glade", r#""minecraft:sky_color": {}"#),
            &context(),
        );
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "core/missing_required_field"),
                Severity::Error,
                "/minecraft:client_biome/components/minecraft:sky_color/sky_color",
            ),
            "{:?}",
            texts(&found)
        );
        assert!(has(
            &found,
            |c| matches!(c.id(), "biome_client/invalid_file"),
            Severity::Error,
            "Invalid Client Biome file"
        ));
        assert!(has(
            &found,
            |c| matches!(c.id(), "biome_client/failed_to_load"),
            Severity::Error,
            &format!("Failed to load client biome document: {PATH}"),
        ));
    }
    let loaded = loads(&biome("1.21.130", "myns:glade", ""), &context());
    assert!(loaded.diagnostics().is_empty());
}

const NAMESPACE_TEXT: &str =
    "identifier has an upper case letter or does not specify any namespace";

/// From 1.21.90 the identifier needs a namespace, and both its parts are checked against the
/// newer pattern.
#[test]
fn from_1_21_90_an_identifier_needs_a_namespace() {
    for (version, identifier) in [
        ("1.21.90", "glade"),
        ("1.21.130", "glade"),
        ("1.21.90", "Myns:glade"),
        ("1.21.90", "myns:"),
        ("1.21.90", ":glade"),
        ("1.21.90", "a,b:c"),
        ("1.21.120", "a/b:c"),
    ] {
        let found = rejected(&biome(version, identifier, ""), &context());
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "biome_client/identifier_namespace"),
                Severity::Error,
                "/minecraft:client_biome/description/identifier",
            ) && has(&found, |_| true, Severity::Error, NAMESPACE_TEXT),
            "{version} {identifier}: {:?}",
            texts(&found)
        );
    }
    loads(&biome("1.21.90", "my.n_s%+-:gl.a_d%e+-", ""), &context());
    loads(&biome("1.21.89", "glade", ""), &context());
}

#[test]
fn an_identifier_with_an_upper_case_letter_is_refused() {
    for (version, identifier) in [("1.21.40", "Glade"), ("1.21.70", "gl ade"), ("1.21.40", "")] {
        let found = rejected(&biome(version, identifier, ""), &context());
        assert!(
            has(
                &found,
                |c| matches!(c.id(), "biome_client/identifier_upper"),
                Severity::Error,
                "identifier has an upper case letter",
            ),
            "{:?}",
            texts(&found)
        );
        one_error(
            &found,
            |c| matches!(c.id(), "biome_client/identifier_upper"),
            "minecraft:client_biome/description/identifier",
        );
    }
}

/// Below 1.21.90 the older pattern reads `+-:` as a range, which holds `,` and `/`; `*` (below
/// `+`) and `;` (above `:`) are outside it.
#[test]
fn below_1_21_90_an_identifier_may_hold_a_comma_or_a_slash() {
    for identifier in ["a/b", "a,b", "a:b:c", "a+b-c.d_e%f0"] {
        loads(&biome("1.21.40", identifier, ""), &context());
    }
    for identifier in ["a*b", "a;b"] {
        let found = rejected(&biome("1.21.40", identifier, ""), &context());
        one_error(
            &found,
            |c| matches!(c.id(), "biome_client/identifier_upper"),
            "minecraft:client_biome/description/identifier",
        );
    }
}

/// In every version a water appearance names its colour or its opacity.
#[test]
fn a_water_appearance_without_colour_or_opacity_is_refused() {
    for version in ["1.21.40", "1.21.120", "1.21.130"] {
        let found = rejected(
            &biome(version, "myns:glade", r#""minecraft:water_appearance": {}"#),
            &context(),
        );
        assert!(
            has(
                &found,
                |c| matches!(c.id(), "biome_client/water_empty"),
                Severity::Error,
                "No surface color or opacity specified. Specify one or remove the component.",
            ),
            "{:?}",
            texts(&found)
        );
        one_error(
            &found,
            |c| matches!(c.id(), "biome_client/water_empty"),
            "minecraft:client_biome/components/minecraft:water_appearance",
        );
    }
    for members in [
        r##""surface_color": "#102030""##,
        r#""surface_opacity": 0.5"#,
    ] {
        loads(
            &biome(
                "1.21.130",
                "myns:glade",
                &format!(r#""minecraft:water_appearance": {{{members}}}"#),
            ),
            &context(),
        );
    }
}

const COLOR_TEXT: &str = "Expected [r, g, b], with values in the 0-255 range, or a hex value with 6 characters (e.g. RGB as #FFFFFF).";

/// Every `Color255RGB` member is `"#RRGGBB"` or three integers; any other form is vanilla's
/// colour error at the member.
#[test]
fn a_colour_of_another_form_is_vanilla_s_colour_error() {
    for (component, member) in [
        ("sky_color", "sky_color"),
        ("dry_foliage_color", "color"),
        ("foliage_appearance", "color"),
        ("grass_appearance", "color"),
        ("water_appearance", "surface_color"),
    ] {
        for bad in [
            r##""#FFFFFFFF""##,
            r##""#FFFFF""##,
            r#""FFFFFF""#,
            r##""#GGGGGG""##,
            "[1, 2]",
            "[1, 2, 3, 4]",
            "[1.5, 2, 3]",
            "7",
        ] {
            let found = rejected(
                &biome(
                    "1.21.130",
                    "myns:glade",
                    &format!(r#""minecraft:{component}": {{"{member}": {bad}}}"#),
                ),
                &context(),
            );
            assert!(
                has_at(
                    &found,
                    |c| matches!(c.id(), "biome_client/color"),
                    Severity::Error,
                    &format!("/minecraft:client_biome/components/minecraft:{component}/{member}"),
                ) && has(&found, |_| true, Severity::Error, COLOR_TEXT),
                "{component} {bad}: {:?}",
                texts(&found)
            );
        }
    }
}

/// One failure of the client's component checks: `bad` is refused with one error, at `at`, with
/// the client's `text`; each of `good` loads without a finding.
fn component_check(bad: &str, good: &[&str], at: &str, text: &str) {
    let found = rejected(&biome("1.21.130", "myns:glade", bad), &context());
    assert!(
        has_at(
            &found,
            |c| c.kind() == Kind::InvalidValue,
            Severity::Error,
            at
        ) && has(&found, |_| true, Severity::Error, text),
        "{bad}: {:?}",
        texts(&found)
    );
    assert_eq!(errors(&found).len(), 1, "{bad}: {:?}", texts(&found));
    for good in good {
        let loaded = loads(&biome("1.21.130", "myns:glade", good), &context());
        assert!(loaded.diagnostics().is_empty(), "{good}");
    }
}

/// `biome_music.volume_multiplier` lies in `[0, 1]`.
#[test]
fn the_music_volume_multiplier_lies_between_0_and_1() {
    let at = "/minecraft:client_biome/components/minecraft:biome_music/volume_multiplier";
    let text = "Volume multiplier must be between 0 and 1, inclusive.";
    let good = [
        r#""minecraft:biome_music": {"volume_multiplier": 0}"#,
        r#""minecraft:biome_music": {"volume_multiplier": 1}"#,
        r#""minecraft:biome_music": {}"#,
    ];
    component_check(
        r#""minecraft:biome_music": {"volume_multiplier": 1.01}"#,
        &good,
        at,
        text,
    );
    component_check(
        r#""minecraft:biome_music": {"volume_multiplier": -0.01}"#,
        &[],
        at,
        text,
    );
}

/// `water_appearance.surface_opacity` lies in `[0, 1]`.
#[test]
fn the_water_surface_opacity_lies_between_0_and_1() {
    let at = "/minecraft:client_biome/components/minecraft:water_appearance/surface_opacity";
    let text = "surface_opacity field must be between 0 and 1, inclusive.";
    let good = [
        r#""minecraft:water_appearance": {"surface_opacity": 0}"#,
        r#""minecraft:water_appearance": {"surface_opacity": 1}"#,
    ];
    component_check(
        r#""minecraft:water_appearance": {"surface_opacity": 1.5}"#,
        &good,
        at,
        text,
    );
    component_check(
        r#""minecraft:water_appearance": {"surface_opacity": -1}"#,
        &[],
        at,
        text,
    );
}

/// `ambient_sounds` names at least one of its six sounds.
#[test]
fn ambient_sounds_name_at_least_one_sound() {
    let at = "/minecraft:client_biome/components/minecraft:ambient_sounds";
    let text = "No addition, loop, mood, or underwater variant sound specified. Specify at least one or remove the component.";
    let good = [
        r#""minecraft:ambient_sounds": {"addition": {"asset": "a", "chance": 1}}"#,
        r#""minecraft:ambient_sounds": {"loop": "a"}"#,
        r#""minecraft:ambient_sounds": {"mood": "a"}"#,
        r#""minecraft:ambient_sounds": {"underwater_addition": {"asset": "a", "chance": 1}}"#,
        r#""minecraft:ambient_sounds": {"underwater_loop": "a"}"#,
        r#""minecraft:ambient_sounds": {"underwater_mood": "a"}"#,
    ];
    component_check(r#""minecraft:ambient_sounds": {}"#, &good, at, text);
    component_check(
        r#""minecraft:ambient_sounds": {"loop": "", "mood": "", "underwater_loop": "", "underwater_mood": ""}"#,
        &[],
        at,
        text,
    );
}

/// `precipitation` has at most one member, whatever its value.
#[test]
fn precipitation_has_at_most_one_type() {
    let at = "/minecraft:client_biome/components/minecraft:precipitation";
    let text = "precipitation: multiple precipitation types set for biome";
    let good = [
        r#""minecraft:precipitation": {}"#,
        r#""minecraft:precipitation": {"ash": 0.5}"#,
        r#""minecraft:precipitation": {"blue_spores": 0}"#,
        r#""minecraft:precipitation": {"red_spores": 3}"#,
        r#""minecraft:precipitation": {"white_ash": 1}"#,
    ];
    component_check(
        r#""minecraft:precipitation": {"ash": 0, "white_ash": 0}"#,
        &good,
        at,
        text,
    );
    component_check(
        r#""minecraft:precipitation": {"blue_spores": 1, "red_spores": 1}"#,
        &[],
        at,
        text,
    );
}

/// A sound's `chance` lies in `[0, 1]`, both ends included.
#[test]
fn a_sound_chance_outside_0_to_1_is_refused() {
    let with = |member: &str, chance: &str| {
        biome(
            "1.21.120",
            "myns:glade",
            &format!(
                r#""minecraft:ambient_sounds": {{"{member}": {{"asset": "x", "chance": {chance}}}}}"#
            ),
        )
    };
    for member in ["addition", "underwater_addition"] {
        for chance in ["1.5", "-0.1", "1.0001"] {
            let found = rejected(&with(member, chance), &context());
            assert!(
                has_at(
                    &found,
                    |c| matches!(c.id(), "core/invalid_value"),
                    Severity::Error,
                    &format!(
                        "/minecraft:client_biome/components/minecraft:ambient_sounds/{member}/chance"
                    ),
                ),
                "{member} {chance}: {:?}",
                texts(&found)
            );
        }
        for chance in ["0", "1", "0.0", "1.0", "0.5"] {
            loads(&with(member, chance), &context());
        }
    }
}

#[test]
fn an_empty_sound_asset_is_refused() {
    for member in ["addition", "underwater_addition"] {
        let found = rejected(
            &biome(
                "1.21.130",
                "myns:glade",
                &format!(
                    r#""minecraft:ambient_sounds": {{"{member}": {{"asset": "", "chance": 0.5}}}}"#
                ),
            ),
            &context(),
        );
        assert!(
            has_at(
                &found,
                |c| matches!(c.id(), "core/invalid_value"),
                Severity::Error,
                &format!(
                    "/minecraft:client_biome/components/minecraft:ambient_sounds/{member}/asset"
                ),
            ),
            "{:?}",
            texts(&found)
        );
    }
}
