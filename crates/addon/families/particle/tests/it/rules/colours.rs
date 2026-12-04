//! The tint's colour: the legacy colour reader's lines, and the colour strings both eras tell.

use bedrock_addon_family_particle::component::{ColorExpr, ParticleAppearanceTinting, TintColor};

use crate::common::{
    CEREAL, COMPONENTS, LEGACY, assert_has, component, effect, findings, found, json, loaded,
    number,
};

/// A tint of `version` whose `color` is `color`.
fn tinting(version: &str, color: &str) -> String {
    effect(
        version,
        &format!(r#""minecraft:particle_appearance_tinting": {{"color": {color}}}"#),
    )
}

/// The legacy colour reader's line for each colour it cannot read; a plain colour it cannot
/// read is also "invalid color", and the tint is white.
#[test]
fn the_legacy_colour_reader_tells_a_colour_it_cannot_read_and_the_tint_is_white() {
    let at = format!("{COMPONENTS}/minecraft:particle_appearance_tinting/color");
    let invalid = format!("Error {at} particle/invalid_color: Component has invalid color field!");
    for (color, line) in [
        (
            "1",
            format!(
                "Error {at} particle/color_shape: Color value isn't a string or array of values"
            ),
        ),
        (
            r#""red""#,
            format!("Error {at} particle/color_string: Color value string has problems!"),
        ),
        (
            "[1, 1]",
            format!("Error {at} particle/color_count: Color value has wrong number of elements"),
        ),
        (
            "[1, 1, 1, 1, 1]",
            format!("Error {at} particle/color_count: Color value has wrong number of elements"),
        ),
        (
            r#"{"gradient": 1, "interpolant": 0}"#,
            format!(
                "Error {at}/gradient particle/gradient: Color gradient area not set up correctly"
            ),
        ),
    ] {
        let effect = loaded(&tinting(LEGACY, color));
        let lines = findings(effect.diagnostics());
        assert_eq!(lines[0], line, "{color}");
        if !color.starts_with('{') {
            assert_eq!(lines[1..], std::slice::from_ref(&invalid)[..], "{color}");
            assert_eq!(
                component(&effect, "minecraft:particle_appearance_tinting"),
                json(r#"{"color": [1, 1, 1, 1]}"#),
                "{color}"
            );
        }
    }
}

/// A colour of a gradient that cannot be read spoils the gradient.
#[test]
fn a_gradient_colour_the_legacy_reader_cannot_read_spoils_the_gradient() {
    let at = format!("{COMPONENTS}/minecraft:particle_appearance_tinting/color");
    let effect = loaded(&effect(
        LEGACY,
        r##""minecraft:particle_appearance_tinting": {"color": {"gradient": ["#FFFFFF", 1], "interpolant": 0}}"##,
    ));
    assert_has(
        effect.diagnostics(),
        &format!("Error {at}/gradient particle/gradient: Color gradient area not set up correctly"),
    );
}

/// The hex forms of a colour string: `#` and one to eight hexadecimal digits.
#[test]
fn a_hex_colour_is_a_hash_and_one_to_eight_hex_digits() {
    for (text, fine) in [
        ("#F", true),
        ("#12345678", true),
        ("#123456789", false),
        ("#", false),
        ("FF0000", false),
        ("#GG0000", false),
    ] {
        let document = tinting(CEREAL, &format!(r#""{text}""#));
        let expected = if fine { vec![] } else { vec![color_string()] };
        assert_eq!(found(&document), expected, "{text}");
    }
}

/// The game's line for a colour string that is no `#` colour.
fn color_string() -> String {
    format!(
        "Error {COMPONENTS}/minecraft:particle_appearance_tinting/color particle/color_string: Color value string has problems!"
    )
}

/// A sign is no hexadecimal digit.
#[test]
fn a_sign_is_no_hex_digit() {
    for text in ["#+FF", "#-1", "# FF"] {
        let document = tinting(CEREAL, &format!(r#""{text}""#));
        assert_eq!(found(&document), [color_string()], "{text}");
    }
}

/// A 1.20.80 colour string that is no `#` colour gets the game's line, and the document loads.
#[test]
fn a_colour_string_that_is_no_hex_colour_is_told_and_loads() {
    let red = loaded(&tinting(CEREAL, r#""red""#));
    assert_eq!(
        findings(red.diagnostics()),
        [
            "Error particle_effect/components/minecraft:particle_appearance_tinting/color particle/color_string: Color value string has problems!"
        ]
    );
}

/// A legacy tint without a `color` is told, and white. (The 1.20.80 reader requires it.)
#[test]
fn a_legacy_tint_without_a_colour_is_told_and_white() {
    let legacy = loaded(&effect(
        LEGACY,
        r#""minecraft:particle_appearance_tinting": {}"#,
    ));
    assert_eq!(
        findings(legacy.diagnostics()),
        [format!(
            "Error {COMPONENTS}/minecraft:particle_appearance_tinting/color particle/no_color: Component has no color field!"
        )]
    );
    let white = [number(1.0), number(1.0), number(1.0), number(1.0)];
    assert_eq!(
        legacy
            .components
            .get::<ParticleAppearanceTinting>()
            .unwrap()
            .color,
        TintColor::Color(ColorExpr::Rgba(white))
    );
}
