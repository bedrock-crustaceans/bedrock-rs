//! Every finding of a file read alone carries the file's pack and path, at a member or at a
//! text that is no JSON.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_client_entity::ClientEntity;
use bedrock_addon_json::JsonPath;
use bedrock_addon_test_support::{assert_located, read_alone};

const PATH: &str = "entity/a.json";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<ClientEntity>(PATH, text)
}

#[test]
fn client_entity_unknown_member_findings_carry_the_file_and_pack() {
    // Loaded or refused, as the family grades an unknown member.
    let (_, findings) = read(
        r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "demo:a", "extra": 1}}}"#,
    );
    assert_located(&findings, PATH);
}

#[test]
fn client_entity_rejection_findings_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}

/// Where the document's findings place a member the 1.8.0 step moved: an animation made of
/// the later of two controllers named `move`.
#[test]
fn a_moved_member_is_placed_as_the_file_has_it() {
    let text = r#"{"format_version": "1.8.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost", "animations": {"controller__move": "animation.x.own"}, "animation_controllers": [{"move": "controller.animation.x.a"}, {"move": "controller.animation.x.b"}]}}}"#;
    let path = PackPath::from_static(PATH);
    let document = ClientEntity::parse(&path, text.as_bytes(), &LoadContext::detached())
        .expect("the file loads");
    let held = JsonPath::of_keys([
        "minecraft:client_entity",
        "description",
        "animations",
        "controller__move",
    ]);
    assert_eq!(
        document.diagnostics().place_of(&held).to_string(),
        "minecraft:client_entity/description/animation_controllers/1/move"
    );
}
