//! A skin pack through the composing crate: the manifest module type that opens it, and the
//! files of such a pack handed to `SkinPack::load`.

use bedrock_addon::families::skin::SkinPack;
use bedrock_addon::load::LoadContext;
use bedrock_addon::pack::PackType;
use bedrock_addon::storage::PackPath;

use crate::skin::common::pack_with;

const SKINS: &str = r#"{
  "serialize_name": "TemplateSkinPack",
  "localization_name": "TemplateSkinPack",
  "skins": [
    { "localization_name": "TemplateSkin1", "geometry": "geometry.humanoid.customSlim",
      "texture": "skin1.png", "type": "free" }
  ]
}"#;

fn skin_pack() -> bedrock_addon::pack::Pack {
    pack_with(
        "skin_pack",
        &[("skins.json", SKINS.as_bytes()), ("skin1.png", b"")],
    )
}

#[test]
fn the_manifest_module_type_skin_pack_opens_a_skin_pack() {
    assert_eq!(skin_pack().pack_type(), PackType::Skins);
}

#[test]
fn the_files_of_a_skin_pack_load_as_its_skins() {
    let pack = skin_pack();
    let bytes = pack.read(&PackPath::from_static("skins.json")).unwrap();
    let paths: Vec<&str> = pack.paths().map(PackPath::as_str).collect();
    let doc = SkinPack::load(Some(&bytes), None, paths, &LoadContext::detached()).unwrap();
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.skins.as_ref().unwrap().len(), 1);
}
