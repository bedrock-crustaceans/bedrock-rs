//! Reading the size of a glyph sheet from its PNG header.

use bedrock_addon_family_font::png_size;

use crate::common::png;

#[test]
fn the_size_of_a_png_is_read_from_its_header() {
    assert_eq!(png_size(&png(512, 128)), Some((512, 128)));
}

#[test]
fn a_file_that_is_no_whole_png_header_has_no_size() {
    assert_eq!(png_size(b"\xff\xd8\xff\xe0 jpeg"), None);
    assert_eq!(png_size(&png(1, 1)[..20]), None, "a cut header");
}
