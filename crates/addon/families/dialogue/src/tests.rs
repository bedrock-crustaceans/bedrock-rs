//! Unit tests of the dialogue module's private parts.

use bedrock_addon_test_support::assert_located;

#[test]
fn findings_carry_the_file_and_pack() {
    use super::DialogueFile;
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_core::pack_identity::PackPath;
    const PATH: &str = "dialogue/a.json";
    let cx = LoadContext::detached();
    let path = PackPath::from_static(PATH);
    // A loaded file with an information (an unknown root member) and a scene a rule drops.
    let text = r#"{"format_version": "1.14.0", "x": 1, "minecraft:npc_dialogue": {"scenes": [{"scene_tag": "a", "text": "x"}, {"text": "y"}]}}"#;
    let document = DialogueFile::parse(&path, text.as_bytes(), &cx).expect("the file loads");
    assert_located(document.diagnostics(), PATH);
    // A file that is no JSON.
    let rejected = DialogueFile::parse(&path, b"{", &cx).expect_err("the file is skipped");
    assert_located(&rejected.diagnostics, PATH);
}
