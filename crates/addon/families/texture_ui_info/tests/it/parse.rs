//! Reading a side file on its own: the nine-slice members, the Aseprite sheet and its tests, the
//! vanilla files, and a file that is refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_texture_ui_info::{SliceSize, TextureUiInfo};

use super::common::{
    REJECTED_SHEETS, SHEET, codes, fixture, located, nineslice, parse, read_at, rejected_sheet,
};

#[test]
fn a_number_slices_all_four_sides_alike() {
    let doc = parse(r#"{ "nineslice_size": 1, "base_size": [4, 4] }"#);
    assert_eq!(
        nineslice(&doc),
        (Some(SliceSize::All(1.0)), Some([4.0, 4.0]))
    );
    assert_eq!(codes(doc.diagnostics()), []);
    assert_eq!(doc.base_size(), [4.0, 4.0]);
}

#[test]
fn four_numbers_slice_each_side() {
    let doc = parse(r#"{ "nineslice_size": [1, 2, 1, 2], "base_size": [3, 5] }"#);
    assert_eq!(
        nineslice(&doc),
        (
            Some(SliceSize::Sides([1.0, 2.0, 1.0, 2.0])),
            Some([3.0, 5.0])
        )
    );
    assert_eq!(codes(doc.diagnostics()), []);
}

#[test]
fn a_slice_size_of_another_shape_is_ignored_with_an_information() {
    for written in ["[1, 2, 3]", "[1, 2, 3, 4, 5]", "[]", "\"4\"", "{}"] {
        let doc = parse(&format!(
            r#"{{ "nineslice_size": {written}, "base_size": [3, 5] }}"#
        ));
        assert_eq!(nineslice(&doc), (None, Some([3.0, 5.0])), "{written}");
        let TextureUiInfo::Nineslice(read) = doc.value() else {
            unreachable!("a nine-slice description")
        };
        assert!(
            read.extra.get("nineslice_size").is_some(),
            "{written}: kept"
        );
        assert_eq!(
            located(doc.diagnostics()),
            [(
                "core/invalid_value",
                Severity::Info,
                "nineslice_size".to_owned()
            )],
            "{written}"
        );
    }
}

#[test]
fn a_base_size_of_another_shape_is_ignored_with_an_information() {
    for written in ["[4]", "[]", "4", "\"4x4\"", "{}"] {
        let doc = parse(&format!(r#"{{ "base_size": {written} }}"#));
        assert_eq!(nineslice(&doc).1, None, "{written}");
        assert_eq!(
            located(doc.diagnostics()),
            [("core/invalid_value", Severity::Info, "base_size".to_owned())],
            "{written}"
        );
    }
}

/// Two elements are enough; more are not read.
#[test]
fn a_base_size_s_elements_after_the_second_are_not_read() {
    assert_eq!(
        nineslice(&parse(r#"{ "base_size": [4, 5, 6] }"#)).1,
        Some([4.0, 5.0])
    );
}

/// The game reads a boolean as the number 1 or 0 in silence; we say so with an information.
#[test]
fn a_boolean_slice_size_reads_as_a_number_with_an_information() {
    for (written, read) in [("true", 1.0), ("false", 0.0)] {
        let doc = parse(&format!(r#"{{ "nineslice_size": {written} }}"#));
        assert_eq!(nineslice(&doc).0, Some(SliceSize::All(read)), "{written}");
        assert_eq!(
            located(doc.diagnostics()),
            [(
                "core/invalid_value",
                Severity::Info,
                "nineslice_size".to_owned()
            )],
            "{written}"
        );
    }
}

#[test]
fn the_vanilla_tiled_page_edge_reads_without_a_finding() {
    let doc = parse(&fixture("vanilla/book_pageedge_left.json"));
    assert_eq!(codes(doc.diagnostics()), [], "tiled is no finding");
    let TextureUiInfo::Nineslice(nineslice) = doc.value() else {
        panic!("a nine-slice")
    };
    assert_eq!(nineslice.tiled, Some(true));
    assert_eq!(
        nineslice.nineslice_size,
        Some(SliceSize::Sides([40.0, 40.0, 0.0, 40.0]))
    );
    assert_eq!(nineslice.base_size, Some([40.0, 120.0]));
    assert_eq!(doc.base_size(), [40.0, 120.0]);
}

#[test]
fn the_vanilla_jump_animation_reads_its_sheet() {
    let doc = parse(&fixture("vanilla/jump-mouse.json"));
    assert_eq!(codes(doc.diagnostics()), []);
    let TextureUiInfo::Aseprite(sheet) = doc.value() else {
        panic!("an Aseprite sheet")
    };
    assert_eq!(sheet.meta.size, [420, 64]);
    // The base size is the whole sheet's, `meta.size`: five frames of 84 × 64.
    assert_eq!(doc.base_size(), [420.0, 64.0], "the base size is meta.size");
    assert_eq!(doc.frames().len(), 5);
    assert_eq!(doc.frames()[1].position, [84, 0]);
    assert_eq!(doc.frames()[0].duration, 1000);
    assert!(doc.total_duration() >= 1100);
}

#[test]
fn the_hash_export_of_a_sheet_is_rejected_at_frames() {
    rejected_sheet(
        r#"{ "frames": { "a.png": { "frame": { "x": 0, "y": 0 }, "duration": 100 } }, "meta": { "image": "x.png", "size": { "w": 16, "h": 8 } } }"#,
        "frames",
    );
    let doc = parse(
        r#"{ "frames": { "a.png": {} }, "meta": { "image": "x.png", "size": { "w": 16, "h": 8 } } }"#,
    );
    assert_eq!(
        located(doc.diagnostics())[0].2,
        "frames",
        "the finding names the failing member"
    );
}

/// The `w` and `h` of a frame are not read: a sheet without them is accepted.
#[test]
fn a_frame_without_its_width_and_height_is_accepted() {
    let doc = parse(&SHEET.replace(r#", "w": 8, "h": 8"#, ""));
    assert!(matches!(doc.value(), TextureUiInfo::Aseprite(_)));
    assert_eq!(
        (doc.frames().len(), doc.total_duration(), doc.base_size()),
        (2, 150, [16.0, 8.0])
    );
    assert_eq!(codes(doc.diagnostics()), []);
}

#[test]
fn an_empty_frame_list_is_a_sheet() {
    let doc =
        parse(r#"{ "frames": [], "meta": { "image": "x.png", "size": { "w": 16, "h": 8 } } }"#);
    assert!(matches!(doc.value(), TextureUiInfo::Aseprite(_)));
    assert_eq!(doc.base_size(), [16.0, 8.0]);
    assert_eq!(codes(doc.diagnostics()), []);
}

/// The boundaries: a duration of 1 and a position of 0 pass.
#[test]
fn a_duration_of_one_is_accepted() {
    let doc = parse(&SHEET.replace("\"duration\": 100", "\"duration\": 1"));
    assert!(matches!(doc.value(), TextureUiInfo::Aseprite(_)));
}

/// Each test of a sheet that fails rejects the sheet, with an information at the member that
/// failed: one failing test each.
#[test]
fn each_failing_test_rejects_the_sheet() {
    for (from, to, member) in REJECTED_SHEETS {
        let text = SHEET.replacen(from, to, 1);
        assert_ne!(text, SHEET, "{from}");
        rejected_sheet(&text, member);
    }
}

/// A null `meta` is no sheet at all: a nine-slice description.
#[test]
fn a_null_meta_is_a_nine_slice_description() {
    let doc = parse(r#"{ "meta": null, "nineslice_size": 2 }"#);
    assert_eq!(nineslice(&doc).0, Some(SliceSize::All(2.0)));
    assert_eq!(codes(doc.diagnostics()), []);
}

/// The determinism fragment's slice loads.
#[test]
fn the_determinism_slice_loads() {
    let path = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
        .join("determinism/resource_pack/textures/ui/determinism_slice.json");
    let text = std::fs::read_to_string(path).unwrap();
    assert!(read_at::<TextureUiInfo>("textures/ui/d.json", &text).is_ok());
}

/// The game ignores the result of the parse and reads nothing; there is nothing to write back
/// either, so the document is rejected.
#[test]
fn a_side_file_that_is_no_json_object_is_rejected() {
    for text in ["{ \"nineslice_size\": ", "", "[]", "4", "null"] {
        let rejected = read_at::<TextureUiInfo>("textures/ui/x.json", text).unwrap_err();
        let finding = rejected.diagnostics.iter().next().unwrap();
        assert!(matches!(finding.code.id(), "core/syntax"), "{text}");
        assert_eq!(finding.severity, Severity::Error);
    }
}
