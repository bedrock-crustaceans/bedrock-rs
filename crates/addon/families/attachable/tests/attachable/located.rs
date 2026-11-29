//! Every finding of a file read alone carries the file's pack and path, at a member or at a
//! text that is no JSON.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_family_attachable::Attachable;
use bedrock_addon_test_support::{assert_located, read_alone};

const PATH: &str = "attachables/a.json";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<Attachable>(PATH, text)
}

#[test]
fn attachable_unknown_member_findings_carry_the_file_and_pack() {
    // Loaded or refused, as the family grades an unknown member.
    let (_, findings) = read(
        r#"{"format_version": "1.10.0", "minecraft:attachable": {"description": {"identifier": "demo:a", "extra": 1}}}"#,
    );
    assert_located(&findings, PATH);
}

#[test]
fn attachable_rejection_findings_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}
