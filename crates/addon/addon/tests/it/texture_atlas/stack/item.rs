//! The item atlas of a stack, `rp.texture_atlases().item_atlas`: the copies merged as JSON from
//! the top, and a copy that is refused.

use crate::texture_atlas::common::{
    Rendered, fixture_file, fixture_stack, pack_index, rendered, stack_of_files,
};
use bedrock_addon::diagnostic::Severity::Info;
use bedrock_addon::families::texture_atlas::{AtlasTextures, TextureAtlas, TextureElement};
use bedrock_addon::id::AtlasKey;
use bedrock_addon::pack::{PackStack, Resource};

/// The item atlas's path in a resource pack.
const ATLAS: &str = "textures/item_texture.json";

/// The one-pack stack of the vanilla item atlas.
fn vanilla() -> PackStack<Resource> {
    stack_of_files(&[&[(ATLAS, fixture_file("item/vanilla.json").as_slice())]])
}

/// The two-pack stack whose top pack's item atlas is the fixture `item/stack/<name>.json` and
/// whose lower pack's is the vanilla item atlas.
fn over_vanilla(name: &str) -> PackStack<Resource> {
    let top = fixture_file(&format!("item/stack/{name}.json"));
    let vanilla = fixture_file("item/vanilla.json");
    stack_of_files(&[&[(ATLAS, top.as_slice())], &[(ATLAS, vanilla.as_slice())]])
}

/// The stack of the pack tree `item/stack/<name>`.
fn stack(name: &str) -> PackStack<Resource> {
    fixture_stack(&format!("item/stack/{name}"))
}

/// The item atlas of `stack`.
fn item(stack: &PackStack<Resource>) -> &TextureAtlas {
    stack.texture_atlases().item().expect("an item atlas")
}

/// The findings of the item atlas without the missing-image warnings (the fixtures ship no
/// image).
fn findings(stack: &PackStack<Resource>) -> Vec<Rendered> {
    rendered(
        stack
            .texture_atlases()
            .item_atlas
            .diagnostics()
            .filter(|finding| finding.code.id() != "core/texture_not_found"),
    )
}

fn path(text: &str) -> TextureElement {
    TextureElement::Path(text.to_owned())
}

#[test]
fn a_higher_pack_adds_a_key() {
    let stack = over_vanilla("merge_new_key");
    let atlas = item(&stack);
    assert_eq!(atlas.len(), 505);
    assert_eq!(
        atlas.get("demo_gem").unwrap().textures,
        AtlasTextures::One(path("textures/items/demo_gem"))
    );
    let origin = |key: &str| {
        let origin = stack
            .texture_atlases()
            .item_atlas
            .origin(&AtlasKey::parse(key));
        origin.unwrap().pack.index()
    };
    assert_eq!(origin("demo_gem"), Some(0));
    assert_eq!(origin("apple"), Some(1));
}

#[test]
fn a_higher_pack_overrides_a_string() {
    let stack = over_vanilla("merge_override_string");
    let atlas = item(&stack);
    assert_eq!(
        atlas.get("apple").unwrap().textures,
        AtlasTextures::One(path("textures/items/demo_apple"))
    );
    assert_eq!(atlas.len(), 504);
    assert_eq!(findings(&stack), []);
}

/// A higher copy without `texture_name` keeps the lower copy's.
#[test]
fn a_higher_copy_without_a_texture_name_keeps_the_lower_one() {
    let stack = over_vanilla("merge_override_string");
    assert_eq!(item(&stack).texture_name, "atlas.items");
}

#[test]
fn a_shorter_array_keeps_the_lower_tail() {
    let stack = over_vanilla("merge_array_tail");
    let lower = vanilla();
    let vanilla = item(&lower).get("axe").unwrap().elements().to_vec();
    let merged = item(&stack).get("axe").unwrap().elements();
    assert_eq!(merged.len(), 7);
    assert_eq!(merged[..2], [path("a"), path("b")]);
    assert_eq!(merged[2..], vanilla[2..]);
}

#[test]
fn a_string_replaces_the_array_whole() {
    let stack = over_vanilla("merge_type_replace");
    let axe = item(&stack).get("axe").unwrap();
    assert_eq!(axe.frame_count(), 1);
    assert_eq!(
        axe.textures,
        AtlasTextures::One(path("textures/items/demo_axe"))
    );
}

#[test]
fn a_null_entry_deletes_nothing() {
    let stack = over_vanilla("merge_null_no_delete");
    let lower = vanilla();
    assert_eq!(item(&stack).get("apple"), item(&lower).get("apple"));
    // The pack that wrote `null` wrote nothing: the tile is still the lower pack's.
    let origin = stack
        .texture_atlases()
        .item_atlas
        .origin(&AtlasKey::parse("apple"));
    assert_eq!(origin.unwrap().pack.index(), Some(1));
    assert_eq!(item(&stack).len(), 504);
    assert_eq!(findings(&stack), []);
}

#[test]
fn object_elements_merge_deep() {
    let stack = stack("merge_object_deep");
    let k = item(&stack).get("k").unwrap();
    let AtlasTextures::One(TextureElement::Layer(layer)) = &k.textures else {
        panic!("not a layer: {:?}", k.textures);
    };
    assert_eq!(layer.path.as_deref(), Some("x"));
    assert_eq!(layer.overlay_color.as_deref(), Some("#ff0000"));
    assert_eq!(layer.overlay_rgb(), Some([0xff, 0, 0]));
}

#[test]
fn a_copy_that_is_no_json_is_skipped_with_an_information() {
    // The game skips it in silence (`loadMetaFile`); we name the pack with an information.
    let stack = over_vanilla("invalid_json_copy");
    assert_eq!(item(&stack).len(), 504);
    let found: Vec<_> = stack.texture_atlases().item_atlas.diagnostics().collect();
    let malformed: Vec<_> = found
        .iter()
        .filter(|finding| finding.code.id() == "core/syntax")
        .collect();
    assert_eq!(malformed.len(), 1);
    assert_eq!(malformed[0].severity, Info);
    assert_eq!(pack_index(malformed[0]), Some(0));
    assert_eq!(findings(&stack).len(), 1);
}
