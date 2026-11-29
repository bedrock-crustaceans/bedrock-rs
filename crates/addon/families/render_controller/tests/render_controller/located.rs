//! Every finding of a file read alone carries the file's pack and path, at a member or at a
//! text that is no JSON.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_family_render_controller::RenderControllerFile;
use bedrock_addon_test_support::{assert_located, read_alone};

const PATH: &str = "render_controllers/x.json";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<RenderControllerFile>(PATH, text)
}

#[test]
fn render_controller_unknown_member_findings_carry_the_file_and_pack() {
    // Loaded or refused, as the family grades an unknown member.
    let (_, findings) = read(
        r#"{"format_version": "1.8.0", "render_controllers": {"controller.render.a": {"geometry": "Geometry.default", "textures": ["Texture.default"], "extra": 1}}}"#,
    );
    assert_located(&findings, PATH);
}

#[test]
fn render_controller_rejection_findings_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}
