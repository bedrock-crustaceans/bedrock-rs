//! `Placed::default_path`: where the writer puts a document of each kind.

use bedrock_addon_core::document::Placed;
use bedrock_addon_core::id::{UiCompositionId, UiRootId};
use bedrock_addon_family_ddui::{
    Component, Control, StyleComponents, UiComposition, UiRoot, UiStyle, UiStyleId,
};

#[test]
fn the_default_paths_are_below_the_two_folders() {
    let root = UiRoot::new(
        UiRootId::parse("demo:shop/main"),
        vec![Control::with_children(Component::Panel, Vec::new())],
    );
    assert_eq!(
        root.default_path().as_str(),
        "ddui/root/demo/shop/main.json"
    );
    let root = UiRoot::new(UiRootId::parse("demo:screen"), Vec::new());
    assert_eq!(root.default_path().as_str(), "ddui/root/demo/screen.json");
    let composition = UiComposition::new(
        UiCompositionId::parse("demo:extra"),
        vec![Control::new(Component::FormDivider)],
    );
    assert_eq!(
        composition.default_path().as_str(),
        "ddui/composition/demo/extra.json"
    );
}

/// A `minecraft:` document is written flat: only a shipped pack may hold the namespace,
/// and its walk does not read sub-folders.
#[test]
fn the_default_path_of_a_minecraft_document_has_no_namespace_folder() {
    let root = UiRoot::new(UiRootId::parse("minecraft:shop/main"), Vec::new());
    assert_eq!(root.default_path().as_str(), "ddui/root/shop_main.json");
    let composition = UiComposition::new(UiCompositionId::parse("minecraft:extra"), Vec::new());
    assert_eq!(
        composition.default_path().as_str(),
        "ddui/composition/extra.json"
    );
}

#[test]
fn the_default_path_of_a_style_is_below_ddui_styling() {
    let style = UiStyle::new(
        UiStyleId::parse("demo:forms/dark"),
        StyleComponents::default(),
    );
    assert_eq!(
        style.default_path().as_str(),
        "ddui/styling/demo/forms/dark.json"
    );
    let style = UiStyle::new(
        UiStyleId::parse("minecraft:dark"),
        StyleComponents::default(),
    );
    assert_eq!(style.default_path().as_str(), "ddui/styling/dark.json");
}
