//! The findings of a side file that loads: negative sizes with the game's assertion texts, and
//! where each finding is.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_texture_ui_info::{SliceSize, TextureUiInfo};

use super::common::{codes, located, nineslice, parse, read_at, texts};

#[test]
fn a_negative_base_size_is_kept_with_the_game_s_assertion() {
    let doc = parse(r#"{ "base_size": [-1, 4] }"#);
    assert_eq!(nineslice(&doc).1, Some([-1.0, 4.0]));
    assert_eq!(located(doc.diagnostics())[0].2, "base_size");
    assert_eq!(
        texts(&doc),
        [(
            "texture_ui_info/negative_base_size",
            Severity::Info,
            "UV Base size can't be negative!".to_owned()
        )]
    );
    // Each component counts, and zero is not negative.
    assert_eq!(texts(&parse(r#"{ "base_size": [4, -0.5] }"#)).len(), 1);
    assert_eq!(codes(parse(r#"{ "base_size": [0, 0] }"#).diagnostics()), []);
}

#[test]
fn a_negative_slice_size_is_kept_with_the_game_s_assertion() {
    let doc = parse(r#"{ "nineslice_size": [-1, 2, 1, 2] }"#);
    assert_eq!(
        nineslice(&doc).0,
        Some(SliceSize::Sides([-1.0, 2.0, 1.0, 2.0]))
    );
    assert_eq!(located(doc.diagnostics())[0].2, "nineslice_size");
    assert_eq!(
        texts(&doc),
        [(
            "texture_ui_info/negative_nineslice",
            Severity::Info,
            "NineSlice cannot be negative".to_owned()
        )]
    );
    let doc = parse(r#"{ "nineslice_size": -0.5 }"#);
    assert_eq!(nineslice(&doc).0, Some(SliceSize::All(-0.5)));
    assert_eq!(texts(&doc).len(), 1);
    assert_eq!(
        codes(parse(r#"{ "nineslice_size": [0, 0, 0, 0] }"#).diagnostics()),
        []
    );
    // The last side counts as the first does.
    assert_eq!(
        texts(&parse(r#"{ "nineslice_size": [1, 2, 1, -2] }"#)).len(),
        1
    );
}

/// Every finding of a file that is read is an information, located in the file: the document
/// loads.
#[test]
fn every_finding_of_a_file_that_loads_is_an_information_in_the_file() {
    let info = read_at::<TextureUiInfo>(
        "textures/ui/x.json",
        r#"{ "nineslice_size": -1, "base_size": [-1, 0] }"#,
    )
    .unwrap();
    assert_eq!(info.diagnostics().len(), 2);
    assert!(
        info.diagnostics()
            .iter()
            .all(|d| d.severity == Severity::Info)
    );
    let first = info.diagnostics().iter().next().unwrap();
    assert_eq!(
        first.location.path.as_ref().unwrap().as_str(),
        "textures/ui/x.json"
    );
}
