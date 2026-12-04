//! Reading a PBR fallback file: the vanilla file, the four- and three-value forms as arrays and
//! as hex, kinds left out or empty, clamped channels and values in neither form.

use bedrock_addon_family_deferred_settings::{Mer, Mers, PbrFallbackSettings, PbrValue};

use crate::common::*;

#[test]
fn the_vanilla_pbr_file_loads_clean_with_the_game_s_values() {
    let document = loads::<PbrFallbackSettings>(&fixture("pbr_fallback/vanilla_global.json"));
    for kind in [
        document.blocks(),
        document.actors(),
        document.particles(),
        document.items(),
    ] {
        assert_eq!(kind, Mers::DEFAULT);
    }
    assert!(document.diagnostics().is_empty());
}

#[test]
fn whole_reals_are_channel_values() {
    let document = loads::<PbrFallbackSettings>(&pbr(&format!(
        r#""blocks": {{"{MERS_KEY}": [10.0, 20.0, 255.0, 0.0]}}, "actors": {{"{MERS_KEY}": [1, 2, 3, 4]}}"#
    )));
    assert_eq!(document.blocks(), mers(10, 20, 255, 0));
    assert_eq!(document.actors(), mers(1, 2, 3, 4));
    assert!(document.diagnostics().is_empty());
}

/// Whether the game's integer reader takes a fraction is not known; we refuse it.
#[test]
fn a_channel_value_with_a_fraction_is_refused() {
    assert_eq!(
        one_error::<PbrFallbackSettings>(&pbr(&format!(
            r#""blocks": {{"{MERS_KEY}": [0, 0, 254.5, 0]}}"#
        ))),
        finding(
            "core/invalid_value",
            &format!("{PBR}/blocks/{MERS_KEY}/2"),
            "invalid value"
        )
    );
}

#[test]
fn the_three_value_pbr_form_reads_with_subsurface_0() {
    let document = loads::<PbrFallbackSettings>(&pbr_three_values());
    assert_eq!(
        document.blocks.as_ref().unwrap().value,
        Some(PbrValue::Mer(Mer {
            metalness: 10,
            emissive: 20,
            roughness: 30
        }))
    );
    assert_eq!(document.blocks(), mers(10, 20, 30, 0));
}

#[test]
fn the_three_value_hex_form_is_metalness_emissive_roughness() {
    let hex =
        loads::<PbrFallbackSettings>(&pbr(&format!(r##""items": {{"{MER_KEY}": "#0A141E"}}"##)));
    assert_eq!(hex.items(), mers(10, 20, 30, 0));
}

#[test]
fn an_empty_pbr_kind_takes_the_game_s_values() {
    let document = loads::<PbrFallbackSettings>(&pbr(r#""blocks": {}"#));
    assert_eq!(document.blocks.as_ref().unwrap().value, None);
    assert_eq!(document.blocks(), Mers::DEFAULT);
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_pbr_kind_left_out_takes_the_game_s_values() {
    let document = loads::<PbrFallbackSettings>(&pbr_items_alone());
    assert!(document.blocks.is_none() && document.actors.is_none());
    assert!(document.particles.is_none());
    assert_eq!(document.blocks(), Mers::DEFAULT);
    assert_eq!(document.actors(), Mers::DEFAULT);
    assert_eq!(document.particles(), Mers::DEFAULT);
    assert_eq!(document.items(), mers(9, 8, 7, 6));
}

#[test]
fn the_eight_digit_hex_pbr_form_has_subsurface_first() {
    let document = loads::<PbrFallbackSettings>(&pbr_hex_forms());
    assert_eq!(document.blocks(), mers(0, 0, 255, 0));
    assert_eq!(document.actors(), mers(0, 255, 0, 0));
    assert_eq!(document.particles(), mers(0x14, 0x1e, 0x28, 0x0a));
    assert_eq!(document.items(), mers(0, 0, 0, 255));
}

#[test]
fn a_pbr_channel_outside_0_255_is_clamped_with_an_info() {
    // The game clamps silently; we say so with an information.
    let document = loads::<PbrFallbackSettings>(&pbr(&format!(
        r#""blocks": {{"{MERS_KEY}": [0, 0, 300, -5]}}, "actors": {{"{MER_KEY}": [256, 255, 0]}}"#
    )));
    assert_eq!(document.blocks(), mers(0, 0, 255, 0));
    assert_eq!(document.actors(), mers(255, 255, 0, 0));
    assert_eq!(
        infos(document.diagnostics()),
        [
            finding(
                "core/clamped_value",
                &format!("{PBR}/blocks/{MERS_KEY}/2"),
                "value clamped into its range"
            ),
            finding(
                "core/clamped_value",
                &format!("{PBR}/blocks/{MERS_KEY}/3"),
                "value clamped into its range"
            ),
            finding(
                "core/clamped_value",
                &format!("{PBR}/actors/{MER_KEY}/0"),
                "value clamped into its range"
            ),
        ]
    );
    assert!(warnings(document.diagnostics()).is_empty());
    // The bounds themselves are not clamped.
    let bounds = loads::<PbrFallbackSettings>(&pbr(&format!(
        r#""blocks": {{"{MERS_KEY}": [0, 255, 0, 255]}}"#
    )));
    assert!(bounds.diagnostics().is_empty());
}

#[test]
fn a_pbr_value_in_neither_form_is_a_type_error_with_the_colour_text() {
    for value in [
        "[0, 0, 255]",
        "[0, 0, 255, 0, 0]",
        r##""#FFF""##,
        r##""#GG000000""##,
        r##""#000000""##,
        r#""000000FF""#,
        "5",
        "{}",
        "true",
    ] {
        assert_eq!(
            one_error::<PbrFallbackSettings>(&pbr(&format!(
                r#""blocks": {{"{MERS_KEY}": {value}}}"#
            ))),
            finding(
                "deferred_settings/rgba",
                &format!("{PBR}/blocks/{MERS_KEY}"),
                RGBA_TEXT
            ),
            "{value}"
        );
    }
    for value in [
        "[0, 0]",
        "[0, 0, 0, 0]",
        r##""#00000000""##,
        r##""#00000""##,
    ] {
        assert_eq!(
            one_error::<PbrFallbackSettings>(&pbr(&format!(
                r#""items": {{"{MER_KEY}": {value}}}"#
            ))),
            finding(
                "deferred_settings/rgb",
                &format!("{PBR}/items/{MER_KEY}"),
                RGB_TEXT
            ),
            "{value}"
        );
    }
    // A bad element is reported at its own index.
    assert_eq!(
        one_error::<PbrFallbackSettings>(&pbr(&format!(
            r#""blocks": {{"{MERS_KEY}": [0, "a", 0, 0]}}"#
        ))),
        finding(
            "deferred_settings/rgba",
            &format!("{PBR}/blocks/{MERS_KEY}/1"),
            RGBA_TEXT
        )
    );
}

#[test]
fn a_pbr_kind_with_both_forms_is_read_by_the_four_value_one() {
    let text = pbr(&format!(
        r#""blocks": {{"{MER_KEY}": [1, 2, 3], "{MERS_KEY}": [4, 5, 6, 7]}}"#
    ));
    let document = loads::<PbrFallbackSettings>(&text);
    assert_eq!(document.blocks(), mers(4, 5, 6, 7));
    assert_eq!(
        at(&infos(document.diagnostics())),
        [(
            "core/unrecognized_field",
            &*format!("{PBR}/blocks/{MER_KEY}")
        )]
    );
}

#[test]
fn a_pbr_kind_that_is_no_object_is_a_type_error() {
    assert_eq!(
        one_error::<PbrFallbackSettings>(&pbr(r#""blocks": [0, 0, 255, 0]"#)),
        finding(
            "core/expected_object",
            &format!("{PBR}/blocks"),
            "expected an object"
        )
    );
}
