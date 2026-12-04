//! Fonts over the game's own files: the font list, the emoticons and the font files of a
//! client install's resource stack load through the `Driver` without an error, and the binary
//! font files of vanilla's `font/` folder (the `.fontdata` metrics, the glyph sheets and the
//! remapping table) read and are written back byte for byte. The sample packs ship no `font/`.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::font::`; without the variable every test skips.

use std::path::Path;

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::font::{
    GlyphPage, GlyphRemapping, SMOOTH_PREFIX, check_glyph_sheet, remapping_path,
};

use crate::common::client_resources::{
    client_install, exactly, files_below, has_extension, one_resource_pack, tally,
};
use crate::common::game_files;

fn check_fonts(source: &str, root: &Path) {
    let set = client_install(root);
    let fonts = set.resource.fonts();
    let counts = tally("fonts", fonts.diagnostics());
    let list = fonts.metadata.value();
    assert_eq!(
        list.fonts.as_ref().map(Vec::len),
        Some(2),
        "{source}: MinecraftTen and OldSmoothFont"
    );
    assert_eq!(
        list.font_aliases.as_ref().map(Vec::len),
        Some(4),
        "{source}"
    );
    // Vanilla's own two: the alias font `unicode` names no font, and SmoothSmall's scale
    // override is written `1`.
    let list_findings: Vec<String> = fonts
        .metadata
        .diagnostics()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        list_findings,
        [
            "font_aliases/3/font_scale_factor_override",
            "font_aliases/2/fonts/1/font_reference"
        ],
        "{source}"
    );
    assert_eq!(
        fonts.emoticons.diagnostics().count(),
        0,
        "{source}: emoticons"
    );
    let emoticons = fonts.emoticons.code_points();
    assert_eq!(
        (emoticons.len(), fonts.emoticons.emoticons.len()),
        (158, 158),
        "{source}: every emoticon registers"
    );
    let ten = fonts
        .true_type_file(list.font("MinecraftTen").unwrap())
        .expect("minecraft-ten.ttf");
    assert_eq!(ten.path.as_str(), "font/minecraft-ten.ttf");
    let pages = fonts.msdf_pages(SMOOTH_PREFIX);
    assert_eq!(pages.len(), 128, "{source}: smooth pages");
    assert!(
        pages
            .iter()
            .all(|page| page.image.is_some() && page.metrics.is_some()),
        "{source}"
    );
    // The two of the font list (the alias font and the scale override) are informations of the
    // crate's own and are all: no finding about a font file.
    exactly(&counts, &[("core/invalid_value (info)", 2)], source);
}

/// The binary font files and the glyph sheets of vanilla's `font/`, from disk.
fn check_font_files(source: &str, root: &Path) {
    let font_dir = root.join("resource_packs/vanilla/font");
    let (mut metrics, mut zero, mut sheets) = (0, 0, 0);
    for name in files_below(&font_dir) {
        let bytes = std::fs::read(font_dir.join(&name)).unwrap();
        if name.ends_with(".fontdata") {
            assert_eq!(bytes.len(), 1028, "{source}: {name}");
            let (page, findings) =
                GlyphPage::from_bytes(&bytes).unwrap_or_else(|e| panic!("{source}: {name}: {e:?}"));
            assert!(
                findings.iter().all(|d| d.severity == Severity::Info),
                "{source}: {name}"
            );
            zero += findings.len();
            assert_eq!(page.to_bytes(), bytes, "{source}: {name} round trip");
            metrics += 1;
        } else if has_extension(&name, "png") && !name.contains('/') {
            assert_eq!(
                check_glyph_sheet(&bytes).len(),
                0,
                "{source}: {name} is a 16 x 16 grid"
            );
            sheets += 1;
        }
    }
    let remapping = std::fs::read(
        root.join("resource_packs/vanilla")
            .join(remapping_path(SMOOTH_PREFIX)),
    )
    .unwrap();
    let (table, findings) = GlyphRemapping::from_bytes(&remapping);
    assert_eq!(findings.len(), 0, "{source}: remapping.dat");
    assert_eq!(table.to_bytes(), remapping);
    assert_eq!(
        table.to_map().len(),
        table.0.len(),
        "{source}: each character once"
    );
    // Vanilla has 143 zero entries across its 128 pages (unused slots).
    assert_eq!(
        (metrics, zero, sheets, table.0.len()),
        (128, 143, 228, 31_232),
        "{source}: .fontdata, advances not positive, glyph sheets, remapping records"
    );
}

#[test]
fn client_install_b_fonts_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_fonts("client install B", &root);
}

#[test]
fn client_install_a_fonts_load_without_errors() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_fonts("client install A", &root);
}

#[test]
fn client_install_b_font_files_read_and_write_back_byte_for_byte() {
    let root = skip!(game_files::CLIENT_INSTALL_B);
    check_font_files("client install B", &root);
}

#[test]
fn client_install_a_font_files_read_and_write_back_byte_for_byte() {
    let root = skip!(game_files::CLIENT_INSTALL_A);
    check_font_files("client install A", &root);
}

/// The sample packs ship no `font/` (their language sheets are under `texts/`).
#[test]
fn the_sample_packs_ship_no_font_folder_and_their_fonts_are_silent() {
    let root = skip!(game_files::SAMPLE_PACKS);
    let dir = root.join("resource_pack");
    assert!(
        !dir.join("font").exists(),
        "the sample packs now ship font/: smoke it"
    );
    let set = one_resource_pack(&dir);
    let fonts = tally("fonts", set.resource.fonts().diagnostics());
    exactly(&fonts, &[], "sample packs: fonts");
}
