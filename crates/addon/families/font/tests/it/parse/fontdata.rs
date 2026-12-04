//! Reading the metrics of an MSDF page (`.fontdata`).

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_font::GlyphPage;

use crate::common::{codes, fontdata, located, shown, vanilla_page_41};

#[test]
fn the_vanilla_metrics_of_page_41_are_read() {
    let bytes = vanilla_page_41();
    assert_eq!(bytes.len(), 1028);
    let (page, diagnostics) = GlyphPage::from_bytes(&bytes).expect("header 0");
    assert_eq!(codes(&diagnostics), []);
    assert_eq!(page.advances.len(), 256);
    assert!(
        (page.width(0x41) - 7.26).abs() < 0.005,
        "U+4141 is {} wide",
        page.width(0x41)
    );
}

#[test]
fn a_page_whose_header_is_not_zero_is_refused() {
    for header in [1, u32::MAX, 0x0100_0000] {
        let refused = GlyphPage::from_bytes(&fontdata(header, &[0.5; 256])).unwrap_err();
        assert_eq!(
            refused.iter().map(shown).collect::<Vec<_>>(),
            [(
                "font/fontdata_version",
                Severity::Info,
                "Version of MSDF data file should be 0".to_owned()
            )]
        );
    }
}

/// The game reads what the file has and leaves the rest of the page at zero.
#[test]
fn a_short_page_leaves_the_missing_advances_at_zero() {
    let (page, diagnostics) = GlyphPage::from_bytes(&fontdata(0, &[0.5; 128])).expect("header 0");
    assert_eq!(page.advances[127], 0.5);
    assert!(page.advances[128..].iter().all(|advance| *advance == 0.0));
    assert_eq!(
        codes(&diagnostics),
        [("core/syntax", Severity::Info)],
        "the absent slots are not reported one by one"
    );
}

#[test]
fn a_cut_float_is_no_advance() {
    let mut bytes = fontdata(0, &[0.5; 2]);
    bytes.truncate(4 + 4 + 3);
    let (page, _) = GlyphPage::from_bytes(&bytes).unwrap();
    assert_eq!(page.advances[..2], [0.5, 0.0]);
}

#[test]
fn bytes_after_the_last_advance_are_reported() {
    let mut bytes = fontdata(0, &[0.5; 256]);
    bytes.extend([9; 5]);
    let (_, diagnostics) = GlyphPage::from_bytes(&bytes).expect("header 0");
    assert_eq!(codes(&diagnostics), [("core/syntax", Severity::Info)]);
    assert_eq!(
        codes(&GlyphPage::from_bytes(&fontdata(0, &[0.5; 256])).unwrap().1),
        [],
        "1028 bytes"
    );
}

#[test]
fn an_advance_that_is_not_positive_is_reported_and_kept() {
    let mut advances = [0.5_f32; 256];
    advances[0x41] = 0.0;
    advances[0x42] = -1.0;
    advances[0x43] = f32::MIN_POSITIVE;
    let (page, diagnostics) = GlyphPage::from_bytes(&fontdata(0, &advances)).unwrap();
    assert_eq!(
        located(&diagnostics),
        [
            ("core/invalid_value", Severity::Info, "65".to_owned()),
            ("core/invalid_value", Severity::Info, "66".to_owned()),
        ]
    );
    assert_eq!(page.width(0x42), -8.0, "the stored value is the width");
}

#[test]
fn a_page_too_short_for_its_header_is_refused() {
    for length in [0, 2, 3] {
        let refused = GlyphPage::from_bytes(&vec![0; length]).unwrap_err();
        assert_eq!(
            codes(&refused),
            [
                ("core/syntax", Severity::Info),
                ("font/fontdata_version", Severity::Info)
            ],
            "{length} bytes"
        );
    }
}

#[test]
fn a_page_of_its_header_alone_has_every_advance_at_zero() {
    let (page, diagnostics) = GlyphPage::from_bytes(&[0; 4]).expect("a whole header");
    assert_eq!(codes(&diagnostics), [("core/syntax", Severity::Info)]);
    assert!(page.advances.iter().all(|advance| *advance == 0.0));
}
