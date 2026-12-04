//! The two forms of a tint, the hex colours inside it, and what the game makes of them.

use bedrock_addon_core::document::Content as _;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_persona::{HexColor, PieceMetadata, TintColor, TintColorOrString};

use crate::common::{META, found, hat_with, value};

#[test]
fn a_tint_base_colour_may_be_channels_of_which_the_set_ones_count() {
    let pieces = hat_with(r##""tint_base_color": { "r_color": "#FF8800" }"##);
    assert_eq!(found(&pieces), Vec::<String>::new());
    let meta = value(&pieces);
    let Some(TintColorOrString::Channels(base)) = &meta.tint_base_color else {
        panic!("{:?}", meta.tint_base_color);
    };
    assert_eq!(base.r_color, Some(HexColor("#FF8800".to_owned())));
    assert_eq!(
        (&base.g_color, &base.b_color, &base.a_color),
        (&None, &None, &None)
    );
    assert_eq!(
        meta.tint_base_color.as_ref().unwrap().slots(),
        [Some(0x00FF_8800), None, None, None]
    );
}

#[test]
fn a_tint_colour_may_be_one_text_that_fills_every_channel() {
    let pieces = hat_with(r##""tint_color": "#ff0000""##);
    assert_eq!(found(&pieces), Vec::<String>::new());
    let meta = value(&pieces);
    assert_eq!(
        meta.tint_color,
        Some(TintColorOrString::String(HexColor("#ff0000".to_owned())))
    );
    assert_eq!(
        meta.tint_color.as_ref().unwrap().slots(),
        [Some(0x00FF_0000); 4]
    );
}

#[test]
fn a_tint_colour_left_out_is_the_empty_text_the_game_reads_as_no_colour() {
    // the default-constructed `TintColor` holds `""` in each of
    // its four colours; the game's hex-string parse of `""`
    // is no colour, so a colour written `""` and one left out are the same slot.
    let pieces = hat_with(r##""tint_base_color": { "r_color": "#FF8800" }"##);
    let Some(TintColorOrString::Channels(base)) = &value(&pieces).tint_base_color else {
        panic!("{:?}", value(&pieces).tint_base_color);
    };
    assert_eq!(base.colors(), ["#FF8800", "", "", ""]);
    assert_eq!(TintColor::default().colors(), ["", "", "", ""]);
    let empty = hat_with(
        r##""tint_base_color": { "r_color": "#FF8800", "g_color": "", "b_color": "", "a_color": "" }"##,
    );
    assert_eq!(found(&empty), Vec::<String>::new());
    let Some(TintColorOrString::Channels(written)) = &value(&empty).tint_base_color else {
        panic!();
    };
    assert_eq!(written.colors(), base.colors());
    assert_eq!(
        value(&empty).tint_base_color.as_ref().unwrap().slots(),
        value(&pieces).tint_base_color.as_ref().unwrap().slots()
    );
}

#[test]
fn every_well_formed_hex_text_is_a_colour_without_a_finding() {
    for good in ["#123456", "#12345678", "#aBcDeF", "#ABCDEF01"] {
        let pieces = hat_with(&format!(
            r#""tint_color": "{good}", "tint_base_color": {{ "r_color": "{good}", "g_color": "{good}", "b_color": "{good}", "a_color": "{good}" }}"#
        ));
        assert_eq!(found(&pieces), Vec::<String>::new(), "{good}");
    }
}

#[test]
fn a_colour_is_read_as_the_game_reads_it() {
    // The first character is dropped unchecked, the rest is `0xAARRGGBB`; no text, no colour.
    assert_eq!(HexColor("#FF8800".to_owned()).argb(), Some(0x00FF_8800));
    assert_eq!(HexColor("#80FF8800".to_owned()).argb(), Some(0x80FF_8800));
    assert_eq!(HexColor("xff".to_owned()).argb(), Some(0xFF));
    assert_eq!(HexColor("#".to_owned()).argb(), Some(0));
    assert_eq!(HexColor("red".to_owned()).argb(), Some(0xED));
    assert_eq!(HexColor(String::new()).argb(), None);
    assert_eq!(
        HexColor("#FFFFFFFFFF".to_owned()).argb(),
        Some(u32::MAX),
        "past 32 bits the number stays at its top"
    );
}

#[test]
fn the_colour_picker_allows_tinting_only_the_recolourable_types_that_allow_it() {
    // Tinting allowed, and one of the five recolourable types (a swatch invalidates the piece
    // from 1.26.40: `strict::color_swatches_is_no_member_from_1_26_40`).
    for (text, allowed) in [
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_hair" }"#,
            true,
        ),
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_skin" }"#,
            true,
        ),
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_facial_hair" }"#,
            true,
        ),
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_mouth" }"#,
            true,
        ),
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_eyes" }"#,
            true,
        ),
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_top" }"#,
            false,
        ),
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_hood" }"#,
            false,
        ),
        (
            r#"{ "piece_id": "x", "piece_name": "hat", "piece_type": "persona_hair", "allow_tint_override": false }"#,
            false,
        ),
    ] {
        let document = PieceMetadata::parse(
            &PackPath::from_static(META),
            text.as_bytes(),
            &LoadContext::detached(),
        )
        .expect("an object");
        assert_eq!(
            document.value().is_color_change_allowed(),
            allowed,
            "{text}"
        );
    }
}
