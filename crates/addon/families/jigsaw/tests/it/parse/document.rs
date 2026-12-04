//! The document around the payload, the same for the four JSON documents: its root members and
//! the bytes it is read from.

use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::diagnostic::{Diagnostics, Kind, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_jigsaw::JigsawStructure;

use crate::common::{context, load, names, rejected};

/// A structure payload.
fn structure() -> String {
    r#"{"description": {"identifier": "demo:a"}, "step": "lakes", "start_pool": "demo:p", "max_depth": 1, "start_height": {"type": "constant", "value": {"absolute": 0}}}"#.to_owned()
}

/// The path every structure here is loaded at.
const PATH: &str = "worldgen/structures/a.json";

/// The code names of the errors.
fn errors(d: &Diagnostics) -> Vec<&'static str> {
    names(d, Severity::Error)
}

#[test]
fn a_third_root_member_rejects_the_document() {
    let text = format!(
        r#"{{"format_version": "1.21.20", "minecraft:jigsaw": {}, "demo": 1}}"#,
        structure()
    );
    let d = rejected::<JigsawStructure>(PATH, &text);
    assert_eq!(
        errors(&d),
        ["core/document_member_count", "jigsaw/structure_failed"]
    );
    assert!(d.iter().any(|f| f.code.is(&codes::DOCUMENT_MEMBER_COUNT)));
}

#[test]
fn an_unreadable_file_gets_the_family_s_failure_line() {
    let d = match load::<JigsawStructure>(PATH, "\u{0}") {
        Ok(_) => panic!("loaded"),
        Err(r) => r.diagnostics,
    };
    assert_eq!(errors(&d).last(), Some(&"jigsaw/structure_failed"));
    let bytes = [0xff_u8, 0xfe, 0x00];
    let d = JigsawStructure::parse(&PackPath::new(PATH).unwrap(), &bytes, &context())
        .expect_err("not UTF-8")
        .diagnostics;
    assert_eq!(errors(&d), ["core/syntax", "jigsaw/structure_failed"]);
}

#[test]
fn a_third_root_member_below_1_21_20_is_a_member_count_error() {
    // Vanilla checks the member count from 1.21.20 only and answers "no parser
    // available" below it; ours checks it at every version. The file is skipped either way.
    let text = format!(
        r#"{{"format_version": "1.21.10", "minecraft:jigsaw": {}, "demo": 1}}"#,
        structure()
    );
    let d = rejected::<JigsawStructure>(PATH, &text);
    assert_eq!(
        errors(&d),
        ["core/document_member_count", "jigsaw/structure_failed"]
    );
    assert!(d.iter().any(|f| f.code.is(&codes::DOCUMENT_MEMBER_COUNT)));
    assert!(
        !d.iter().any(|f| f.kind() == Kind::UnsupportedVersion),
        "{d:?}"
    );
}
