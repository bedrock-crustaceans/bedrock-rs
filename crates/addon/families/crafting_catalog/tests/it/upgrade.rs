//! The chain's one step, from the 1.21.60 struct to the 1.26.50 one, read as written then upgraded.

use bedrock_addon_core::document::JsonDocument as _;

use super::common::*;

#[test]
fn reading_as_written_then_upgrading_gives_the_load() {
    use bedrock_addon_core::load::LoadContext;
    use bedrock_addon_core::pack_identity::PackPath;
    use bedrock_addon_family_crafting_catalog::CraftingCatalog;
    use bedrock_addon_family_crafting_catalog::history::CatalogHistory;
    let path = PackPath::from_static(PATH);
    let cx = LoadContext::detached();
    for (version, older) in [("1.21.60", true), ("1.26.50", false)] {
        let text = fixture("all_categories.json").replace("1.21.60", version);
        let written = CraftingCatalog::parse_as_written(&path, text.as_bytes(), &cx).unwrap();
        assert_eq!(
            matches!(written.value(), CatalogHistory::V1_21_60(_)),
            older,
            "{version}"
        );
        let upgraded = CatalogHistory::upgrade(written, &cx).unwrap();
        assert_eq!(upgraded.value(), loads(&text).value(), "{version}");
    }
}
