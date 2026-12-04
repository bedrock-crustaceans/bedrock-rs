//! Reading the remapping table of an MSDF font (`remapping.dat`) and where it lies.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_font::{GlyphRemapping, RemapEntry, SMOOTH_PREFIX, remapping_path};

use crate::common::{codes, located, remapping_records};

#[test]
fn remapping_records_are_read_in_order() {
    let (remapping, _) = GlyphRemapping::from_bytes(&remapping_records());
    assert_eq!(remapping.0.len(), 3);
    assert_eq!(
        remapping.0[0],
        RemapEntry {
            from: 0x4EBA,
            to: 0x2100
        }
    );
}

#[test]
fn the_last_record_of_a_character_stands() {
    let (remapping, _) = GlyphRemapping::from_bytes(&remapping_records());
    let map = remapping.to_map();
    assert_eq!(
        (map[&0x4EBA], map[&0x0041], map.len()),
        (0x2101, 0x2100, 2),
        "the last record of a character stands"
    );
}

#[test]
fn a_character_mapped_twice_and_bytes_after_the_last_record_are_reported() {
    let mut bytes = remapping_records();
    bytes.extend([1, 2]);
    let (remapping, diagnostics) = GlyphRemapping::from_bytes(&bytes);
    assert_eq!(remapping.0.len(), 3);
    assert_eq!(
        located(&diagnostics),
        [
            ("core/syntax", Severity::Info, "1".to_owned()),
            ("core/syntax", Severity::Info, String::new()),
        ]
    );
}

#[test]
fn whole_records_each_character_once_have_no_finding() {
    assert_eq!(
        codes(&GlyphRemapping::from_bytes(&remapping_records()[4..]).1),
        [],
        "whole records, each character once"
    );
}

#[test]
fn a_table_shorter_than_one_record_is_empty() {
    assert_eq!(
        GlyphRemapping::from_bytes(&[1, 2, 3]).0,
        GlyphRemapping::default()
    );
}

#[test]
fn the_remapping_table_lies_in_the_directory_of_the_page_prefix() {
    assert_eq!(
        remapping_path("font/myfont/page_"),
        "font/myfont/remapping.dat"
    );
    assert_eq!(remapping_path(SMOOTH_PREFIX), "font/smooth/remapping.dat");
    assert_eq!(remapping_path("page_"), "remapping.dat");
}
