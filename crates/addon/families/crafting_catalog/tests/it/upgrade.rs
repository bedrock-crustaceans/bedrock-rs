//! The chain's one step, from the 1.21.60 struct to the 1.26.50 one: a plain copy.

use bedrock_addon_core::document::JsonDocument as _;
use bedrock_addon_core::version::FormatVersion;

use super::common::*;

#[test]
fn the_step_to_1_26_50_is_a_plain_copy() {
    let text = fixture("all_categories.json");
    let at_1_21_60 = loads(&text);
    let at_1_26_50 = loads(&text.replace("1.21.60", "1.26.50"));
    assert_eq!(at_1_21_60.value(), at_1_26_50.value());
    assert_eq!(
        at_1_21_60.version().parsed_as,
        FormatVersion::new(1, 21, 60)
    );
    assert_eq!(
        at_1_26_50.version().parsed_as,
        FormatVersion::new(1, 26, 50)
    );
    assert!(at_1_26_50.diagnostics().is_empty());
}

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
