//! Every finding of a file read alone carries the file's pack and path, at a member or at a
//! text that is no JSON.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_family_ddui::UiRoot;
use bedrock_addon_test_support::{assert_located, read_alone};

const PATH: &str = "ddui/root/test.json";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<UiRoot>(PATH, text)
}

/// An unknown member of the payload refuses the file at the member; that finding, and the
/// closing line, carry the file and pack.
#[test]
fn an_unknown_member_finding_carries_the_file_and_pack() {
    let text = crate::common::demo_screen().replace(
        r#""attribs": { "root_point""#,
        r#""extra": 1, "attribs": { "root_point""#,
    );
    let (loaded, findings) = read(&text);
    assert!(!loaded);
    assert!(
        findings
            .iter()
            .any(|f| f.code.id() == "core/unrecognized_field"
                && f.location.json_path.to_string() == "minecraft:ui-root/extra"),
        "{findings:#?}"
    );
    assert_located(&findings, PATH);
}

#[test]
fn the_findings_of_a_refused_file_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}
