//! `parse_as_written` and the upgrade: the two halves of a load.

use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::id::PoiTagId;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::versioning::Single;
use bedrock_addon_family_poi::history::{upgrade_tag, upgrade_type};
use bedrock_addon_family_poi::{PoiTag, PoiType};

use super::common::{context, fixture};

#[test]
fn a_type_parsed_as_written_and_upgraded_is_the_loaded_type() {
    let path = PackPath::new("poi/blocks/guild_hall.json").unwrap();
    let text = fixture("block_full/poi/blocks/guild_hall.json");
    let cx = context();
    let as_written = PoiType::parse_as_written(&path, text.as_bytes(), &cx).expect("parses");
    let Single(inner) = as_written.value();
    let loaded = PoiType::parse(&path, text.as_bytes(), &cx).expect("loads");
    assert_eq!(inner, loaded.value());
    let upgraded = upgrade_type(as_written, &cx).expect("upgrades");
    assert_eq!(upgraded, loaded);
}

#[test]
fn a_tag_parsed_as_written_keeps_its_edge_to_itself_until_the_upgrade() {
    let path = PackPath::new("poi/tags/a.json").unwrap();
    let text = fixture("tag_self_parent/poi/tags/a.json");
    let cx = context();
    let as_written = PoiTag::parse_as_written(&path, text.as_bytes(), &cx).expect("parses");
    let Single(inner) = as_written.value();
    assert_eq!(
        inner.parents(),
        [PoiTagId::from_static("test:a")],
        "as written: the validation has not run"
    );
    let upgraded = upgrade_tag(as_written, &cx).expect("upgrades");
    assert_eq!(
        upgraded,
        PoiTag::parse(&path, text.as_bytes(), &cx).expect("loads")
    );
    assert!(upgraded.parents().is_empty());
}

#[test]
fn a_rejected_file_is_rejected_as_written_too() {
    let path = PackPath::new("poi/blocks/forge.json").unwrap();
    let bad = fixture("below_floor/poi/blocks/forge.json");
    assert!(PoiType::parse_as_written(&path, bad.as_bytes(), &context()).is_err());
}
