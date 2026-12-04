//! The locale overlay `texts/<code>/`: the lookup order `locale_overlay_paths` gives inside one
//! pack, and which pack's copy a client reads for the `overlay/` fixtures.

use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_lang::{Language, locale_overlay_paths};

use super::common::*;

/// The lookup order inside one pack, as text.
fn paths(language: &str, path: &str, subpack: Option<&str>) -> Vec<String> {
    let subpack = subpack.map(|folder| PackPath::new(folder).unwrap());
    locale_overlay_paths(
        &Language::new(language),
        &PackPath::new(path).unwrap(),
        subpack.as_ref(),
    )
    .iter()
    .map(ToString::to_string)
    .collect()
}

/// Every file below fixture directory `dir`, as pack-relative paths, sorted.
fn files_below(dir: &str) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((relative, std::fs::read(&path).unwrap()));
            }
        }
    }
    let root = fixtures().join(dir);
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out.sort();
    out
}

/// One pack of an overlay case: its files and its selected subpack folder.
struct OverlayPack {
    files: Vec<(String, Vec<u8>)>,
    subpack: Option<&'static str>,
}

/// The packs of `overlay/<case>`, top first, none with a selected subpack.
fn packs(case: &str) -> Vec<OverlayPack> {
    let mut folders: Vec<String> = std::fs::read_dir(fixtures().join("overlay").join(case))
        .unwrap()
        .filter_map(|entry| entry.unwrap().file_name().into_string().ok())
        .collect();
    folders.sort();
    folders.reverse();
    folders
        .iter()
        .map(|folder| OverlayPack {
            files: files_below(&format!("overlay/{case}/{folder}")),
            subpack: None,
        })
        .collect()
}

/// What a client whose language is `language` reads for `path` from the stack `packs` (top
/// first): the first pack that has any copy gives its first copy in lookup order. Returns the
/// pack's index and the file's bytes.
fn read(packs: &[OverlayPack], language: &str, path: &str) -> Option<(usize, String)> {
    packs.iter().enumerate().find_map(|(index, pack)| {
        paths(language, path, pack.subpack)
            .iter()
            .find_map(|candidate| {
                pack.files
                    .iter()
                    .find(|(file, _)| file == candidate)
                    .map(|(_, bytes)| (index, String::from_utf8(bytes.clone()).unwrap()))
            })
    })
}

const SHEET: &str = "font/glyph_30.png";

#[test]
fn a_pack_is_asked_for_its_overlay_copy_and_then_its_root_copy() {
    assert_eq!(
        paths("ja_JP", SHEET, None),
        ["texts/ja_JP/font/glyph_30.png", "font/glyph_30.png"]
    );
}

#[test]
fn the_overlay_folder_is_named_by_the_code_as_the_language_list_has_it() {
    assert_eq!(
        paths("Klingon", "a.json", None),
        ["texts/Klingon/a.json", "a.json"]
    );
}

#[test]
fn the_selected_subpack_comes_first_with_its_own_overlay() {
    assert_eq!(
        paths("ja_JP", SHEET, Some("subpacks/hd")),
        [
            "subpacks/hd/texts/ja_JP/font/glyph_30.png",
            "subpacks/hd/font/glyph_30.png",
            "texts/ja_JP/font/glyph_30.png",
            "font/glyph_30.png",
        ]
    );
}

#[test]
fn a_code_that_is_no_folder_name_has_no_overlay() {
    for code in ["..", ".", "a:b", "", "ja_JP/", "/ja_JP", "ja/JP", "ja\\JP"] {
        assert_eq!(paths(code, SHEET, None), [SHEET], "{code:?}");
    }
}

#[test]
fn a_font_sheet_is_the_overlay_copy_for_its_language_only() {
    let packs = packs("font_sheet");
    assert_eq!(read(&packs, "ja_JP", SHEET), Some((0, "B".to_owned())));
    assert_eq!(read(&packs, "en_US", SHEET), Some((0, "A".to_owned())));
}

#[test]
fn the_top_packs_overlay_copy_wins_over_a_lower_root_copy() {
    let packs = packs("fallthrough_overlay_on_top");
    assert_eq!(read(&packs, "ja_JP", SHEET), Some((0, "B".to_owned())));
}

#[test]
fn a_language_the_top_pack_has_no_copy_for_falls_through_to_the_lower_pack() {
    let packs = packs("fallthrough_overlay_on_top");
    assert_eq!(read(&packs, "en_US", SHEET), Some((1, "A".to_owned())));
}

#[test]
fn the_top_packs_root_copy_wins_over_a_lower_overlay_copy() {
    let packs = packs("fallthrough_root_on_top");
    assert_eq!(read(&packs, "ja_JP", SHEET), Some((0, "A".to_owned())));
}

#[test]
fn the_selected_subpack_comes_before_the_parents_overlay() {
    let mut packs = packs("subpack_first");
    packs[0].subpack = Some("subpacks/hd");
    assert_eq!(read(&packs, "ja_JP", SHEET), Some((0, "C".to_owned())));
}

#[test]
fn without_a_selected_subpack_the_parents_overlay_copy_is_read() {
    let packs = packs("subpack_first");
    assert_eq!(read(&packs, "ja_JP", SHEET), Some((0, "B".to_owned())));
}

#[test]
fn any_path_is_overlaid_not_only_font_sheets() {
    let packs = packs("any_path");
    let stone = "textures/blocks/stone.png";
    assert_eq!(read(&packs, "ja_JP", stone), Some((0, "B".to_owned())));
    assert_eq!(read(&packs, "en_US", stone), Some((0, "A".to_owned())));
    assert_eq!(read(&packs, "ja_JP", "textures/blocks/dirt.png"), None);
}
