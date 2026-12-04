//! The billboard: its direction and its uv, the legacy parser's lines for them and the 1.20.80
//! reader's.

use bedrock_addon_family_particle::component::ParticleAppearanceBillboard;

use crate::common::{
    CEREAL, COMPONENTS, LEGACY, assert_kept_errors, assert_lacks, effect, findings, found, loaded,
    number,
};

const BILLBOARD: &str = "particle_effect/components/minecraft:particle_appearance_billboard";

/// The legacy parser's closing line for a direction it could not read.
const PROPERLY: &str = "The direction sub section is not properly defined!";

/// A uv the legacy parser reads after the direction.
const UV: &str =
    r#""uv": {"texture_width": 16, "texture_height": 16, "uv": [1, 1], "uv_size": [2, 2]}"#;

/// The billboard component's direction read fails (no object, or `custom` without
/// `custom_direction`): its line, then "not properly defined", and the parse returns before
/// `uv`. The lines are content-log errors after which the effect loads: kept errors; the
/// unread uv is our own note, an information.
#[test]
fn a_legacy_billboard_whose_direction_fails_leaves_its_uv_unread() {
    for (direction, id, first) in [
        (
            r#""x""#,
            "direction_not_object",
            "The direction subsection is not defined as a proper json object!",
        ),
        (
            r#"{"mode": "custom"}"#,
            "direction_custom",
            "The 'direction' sub section is not defined as a proper json object!",
        ),
    ] {
        let text = effect(
            LEGACY,
            &format!(
                r#""minecraft:particle_appearance_billboard": {{"size": [1, 1], "direction": {direction}, {UV}}}"#
            ),
        );
        let document = loaded(&text);
        assert_kept_errors(document.diagnostics(), 2);
        assert_eq!(
            findings(document.diagnostics()),
            [
                format!("Error {BILLBOARD}/direction particle/{id}: {first}"),
                format!(
                    "Error {BILLBOARD}/direction particle/direction_not_properly_defined: {PROPERLY}"
                ),
                format!("Info {BILLBOARD}/uv core/invalid_value: invalid value"),
            ],
            "{direction}"
        );
    }
}

/// A mode outside the two logs its line and the read goes on: the uv is read.
#[test]
fn a_legacy_direction_mode_outside_the_two_leaves_the_uv_read() {
    let mode = effect(
        LEGACY,
        &format!(
            r#""minecraft:particle_appearance_billboard": {{"size": [1, 1], "direction": {{"mode": "sideways"}}, {UV}}}"#
        ),
    );
    let document = loaded(&mode);
    assert_lacks(document.diagnostics(), PROPERLY);
    assert_lacks(document.diagnostics(), "invalid value");
}

/// The 1.20.80 reader has no "not properly defined" line.
#[test]
fn the_1_20_80_reader_has_no_line_for_a_direction_not_properly_defined() {
    let cereal = effect(
        CEREAL,
        &format!(
            r#""minecraft:particle_appearance_billboard": {{"size": [1, 1], "direction": {{"mode": "custom"}}, {UV}}}"#
        ),
    );
    assert_lacks(loaded(&cereal).diagnostics(), PROPERLY);
}

/// A `custom` direction mode needs its `custom_direction`, in both eras; the legacy billboard
/// adds its own line when `_parseDirection` fails, a kept error.
#[test]
fn a_custom_direction_mode_without_its_direction_is_told() {
    let at = format!("{COMPONENTS}/minecraft:particle_appearance_billboard/direction");
    for version in [LEGACY, CEREAL] {
        let custom = effect(
            version,
            r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "direction": {"mode": "custom"}}"#,
        );
        let first = format!(
            "Error {at} particle/direction_custom: The 'direction' sub section is not defined as a proper json object!"
        );
        if version == LEGACY {
            assert_eq!(
                findings(loaded(&custom).diagnostics()),
                [
                    first,
                    format!(
                        "Error {at} particle/direction_not_properly_defined: The direction sub section is not properly defined!"
                    )
                ]
            );
        } else {
            assert_eq!(found(&custom), [first], "{version}");
        }
    }
}

#[test]
fn a_direction_derived_from_the_velocity_needs_no_custom_direction() {
    for version in [LEGACY, CEREAL] {
        let derived = effect(
            version,
            r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "direction": {"mode": "derive_from_velocity"}}"#,
        );
        assert_eq!(found(&derived), [] as [&str; 0], "{version}");
    }
}

/// A legacy billboard of `direction` with a `uv` that is no object.
fn legacy_direction(direction: &str) -> String {
    effect(
        LEGACY,
        &format!(
            r#""minecraft:particle_appearance_billboard": {{"size": [1, 1], "direction": {direction}, "uv": 1}}"#
        ),
    )
}

/// A direction that is no object ends the parse before `uv`: no "bad uv data!"; the effect
/// loads (a kept error).
#[test]
fn a_legacy_direction_that_is_no_object_leaves_the_uv_unread() {
    let at = format!("{COMPONENTS}/minecraft:particle_appearance_billboard/direction");
    assert_eq!(
        findings(loaded(&legacy_direction("1")).diagnostics()),
        [
            format!(
                "Error {at} particle/direction_not_object: The direction subsection is not defined as a proper json object!"
            ),
            format!(
                "Error {at} particle/direction_not_properly_defined: The direction sub section is not properly defined!"
            ),
            format!(
                "Info {COMPONENTS}/minecraft:particle_appearance_billboard/uv core/invalid_value: invalid value"
            ),
        ]
    );
}

#[test]
fn a_legacy_direction_mode_outside_the_two_is_told() {
    let at = format!("{COMPONENTS}/minecraft:particle_appearance_billboard/direction");
    assert_eq!(
        found(&legacy_direction(r#"{"mode": "sideways"}"#))[0],
        format!(
            "Error {at}/mode particle/direction_mode: The 'direction' sub section is not using a valid mode!"
        )
    );
}

/// The legacy uv reader's lines: a flipbook that is no object, and the sizes spelled
/// `texturewidth` and `textureheight`.
#[test]
fn the_legacy_uv_reader_tells_a_bad_flipbook_and_misnamed_sizes() {
    let uv = effect(
        LEGACY,
        r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "uv": {"texturewidth": 16, "textureheight": 16, "flipbook": 1}}"#,
    );
    let at_uv = format!("{COMPONENTS}/minecraft:particle_appearance_billboard/uv");
    let lines = found(&uv);
    for line in [
        format!("Error {at_uv}/flipbook particle/bad_flipbook: bad data!"),
        format!(
            "Error {at_uv}/texturewidth particle/texture_width_name: texture width field needs to be named 'texture_width'"
        ),
        format!(
            "Error {at_uv}/textureheight particle/texture_height_name: texture height field needs to be named 'texture_height'"
        ),
    ] {
        assert!(lines.contains(&line), "{line} in {lines:#?}");
    }
}

/// The legacy parser has no "missing uv" lines.
#[test]
fn the_legacy_uv_reader_has_no_line_for_a_missing_uv() {
    let bare = effect(
        LEGACY,
        r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "uv": {}}"#,
    );
    assert_eq!(found(&bare), [] as [&str; 0]);
}

/// A 1.20.80 billboard whose `uv` is `uv`.
fn cereal_uv(uv: &str) -> String {
    effect(
        CEREAL,
        &format!(r#""minecraft:particle_appearance_billboard": {{"size": [1, 1], "uv": {uv}}}"#),
    )
}

/// A 1.20.80 `uv` without a flipbook says what it misses, and the two members are at their
/// defaults.
#[test]
fn a_1_20_80_uv_without_uv_and_uv_size_is_told_of_both() {
    let at_uv = "particle_effect/components/minecraft:particle_appearance_billboard/uv";
    let bare = loaded(&cereal_uv(r#"{"texture_width": 16, "texture_height": 16}"#));
    assert_eq!(
        findings(bare.diagnostics()),
        [
            format!("Error {at_uv} particle/missing_uv: missing uv field"),
            format!("Error {at_uv} particle/missing_uv_size: missing uv_size field"),
        ]
    );
    let stored = bare
        .components
        .get::<ParticleAppearanceBillboard>()
        .unwrap();
    let uv = stored.uv.as_ref().unwrap();
    assert_eq!((uv.uv.clone(), uv.uv_size.clone()), (None, None));
    assert_eq!(uv.uv(), [number(0.0), number(0.0)]);
    assert_eq!(uv.uv_size(), [number(1.0), number(1.0)]);
}

#[test]
fn a_1_20_80_uv_with_a_flipbook_needs_neither_uv_nor_uv_size() {
    let flipbook = loaded(&cereal_uv(
        r#"{"texture_width": 16, "texture_height": 16, "flipbook": {"base_UV": [0, 0], "max_frame": 4}}"#,
    ));
    assert_eq!(findings(flipbook.diagnostics()), [] as [&str; 0]);
}

#[test]
fn a_1_20_80_uv_with_one_of_uv_and_uv_size_is_told_of_the_other() {
    let at_uv = "particle_effect/components/minecraft:particle_appearance_billboard/uv";
    let no_size = loaded(&cereal_uv(r#"{"uv": [0, 0]}"#));
    assert_eq!(
        findings(no_size.diagnostics()),
        [format!(
            "Error {at_uv} particle/missing_uv_size: missing uv_size field"
        )]
    );
    let no_uv = loaded(&cereal_uv(r#"{"uv_size": [1, 1]}"#));
    assert_eq!(
        findings(no_uv.diagnostics()),
        [format!(
            "Error {at_uv} particle/missing_uv: missing uv field"
        )]
    );
}
