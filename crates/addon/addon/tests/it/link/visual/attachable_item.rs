//! The item an attachable is drawn for, `description.item`
//! (`src/pack/link/visual/attachable_item.rs`): one a behaviour pack defines, the item of a
//! block of the stack, or one of the game's, compared byte for byte.

use bedrock_addon::diagnostic::{DiagnosticDetail, Kind, ReferenceHint};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{
    behavior_pack, game_link_with as link_with, hosted, in_file, resource_pack, stacks_of,
};
use super::common::*;
use attachable_at as at;

/// The hints of the `UnresolvedReference` findings about an item in the attachable's file.
fn item_hints(members: &str, load: LoadOptions) -> Vec<(String, String, Option<ReferenceHint>)> {
    let known = item("Example:Wand");
    let text = attachable("example:wand", members);
    // Ours: the game's attachable never matches an item at render time without a line
    // an information, a lint.
    let found = link_with(
        &[("items/wand.json", &known)],
        &[(WAND, &text)],
        load,
        LinkOptions::default(),
    );
    in_file(&found, WAND)
        .into_iter()
        .filter_map(|finding| match finding.detail.as_deref() {
            Some(DiagnosticDetail::Reference {
                kind: "item",
                id,
                hint,
            }) => {
                assert_eq!(finding.code.id(), NOTE);
                assert_eq!(finding.severity, INFO);
                Some((
                    finding.location.json_path.to_string(),
                    id.clone(),
                    hint.clone(),
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn an_item_a_pack_defines_or_the_game_has_resolves_byte_for_byte() {
    // The pack's item as it is written there, and one of the game's.
    assert_eq!(
        item_hints(r#""item": "Example:Wand""#, LoadOptions::default()),
        []
    );
    assert_eq!(
        item_hints(
            r#""item": {"minecraft:bow": "1.0"}"#,
            LoadOptions::default()
        ),
        []
    );
    // No member, no reference: the attachable is drawn for the item of its own name.
    assert_eq!(item_hints("", LoadOptions::default()), []);
}

#[test]
fn an_item_that_differs_in_case_is_noted_with_the_item_meant() {
    assert_eq!(
        item_hints(r#""item": "example:wand""#, LoadOptions::default()),
        [(
            at("item"),
            "example:wand".to_owned(),
            Some(ReferenceHint::CaseMismatch("Example:Wand".to_owned()))
        )]
    );
    assert_eq!(
        item_hints(
            r#""item": {"Minecraft:Bow": "1.0"}"#,
            LoadOptions::default()
        ),
        [(
            at("item/Minecraft:Bow"),
            "Minecraft:Bow".to_owned(),
            Some(ReferenceHint::CaseMismatch("minecraft:bow".to_owned()))
        )]
    );
}

#[test]
fn an_item_without_its_namespace_is_noted_as_no_minecraft_is_assumed() {
    assert_eq!(
        item_hints(r#""item": "bow""#, LoadOptions::default()),
        [(
            at("item"),
            "bow".to_owned(),
            Some(ReferenceHint::MissingNamespace)
        )]
    );
}

#[test]
fn an_item_nothing_has_is_noted_without_a_hint() {
    assert_eq!(
        item_hints(
            r#""item": {"example:nothing": "1.0"}"#,
            LoadOptions::default()
        ),
        [(
            at("item/example:nothing"),
            "example:nothing".to_owned(),
            None
        )]
    );
}

#[test]
fn a_host_answers_for_the_items_of_the_game_yes_or_no() {
    let host = || hosted(&[("item", "demo:hosted")]);
    assert_eq!(item_hints(r#""item": "demo:hosted""#, host()), []);
    // The host is believed when it says no: the crate's own list is not asked.
    assert_eq!(
        item_hints(r#""item": "minecraft:bow""#, host()),
        [(at("item"), "minecraft:bow".to_owned(), None)]
    );
    assert_eq!(
        item_hints(r#""item": "Demo:Hosted""#, host()),
        [(
            at("item"),
            "Demo:Hosted".to_owned(),
            Some(ReferenceHint::CaseMismatch("demo:hosted".to_owned()))
        )]
    );
}

/// Every block has an item of its name.
#[cfg(feature = "block_server")]
#[test]
fn the_item_of_a_block_of_the_stack_resolves() {
    let lamp = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp"}, "components": {}}}"#;
    let text = attachable("example:wand", r#""item": "demo:lamp""#);
    let found = link_with(
        &[("blocks/lamp.json", lamp)],
        &[(WAND, &text)],
        LoadOptions::default(),
        LinkOptions {
            lints: false,
            ..Default::default()
        },
    );
    assert_eq!(told(&found, "rp 2", WAND), []);
}

/// A binding outlives the document it came from: the definition a higher pack replaces
/// leaves its `item` behind, and the finding is at the file that wrote it.
#[test]
fn a_binding_of_a_replaced_document_is_told_at_its_own_file() {
    let lower = attachable("example:wand", r#""item": "example:lost""#);
    let higher = attachable(
        "example:wand",
        r#""min_engine_version": "1.20.0", "item": "minecraft:bow""#,
    );
    let set = stacks_of(
        vec![behavior_pack(1, &[])],
        vec![
            resource_pack(2, &[("attachables/new.json", &higher)]),
            resource_pack(3, &[(WAND, &lower)]),
        ],
        LoadOptions::default(),
    );
    let found = set.link();
    assert_eq!(
        told(&found, "rp 3", WAND),
        [says(NOTE, INFO, &at("item"), "item", "example:lost")]
    );
    assert_eq!(told(&found, "rp 2", "attachables/new.json"), []);
}

/// The link findings about [`WAND`] of a stack whose one resource pack holds the attachable
/// `example:wand` with `members` and whose one behaviour pack holds `behavior`.
fn wand_linked(members: &str, behavior: &[(&str, &str)]) -> bedrock_addon::diagnostic::Diagnostics {
    let wand = attachable("example:wand", members);
    let resource = [(WAND, wand.as_str())];
    let set = if behavior.is_empty() {
        stack(&[pack(&resource)])
    } else {
        stacks(
            &[pack(behavior)],
            &[pack(&resource)],
            LoadOptions::default(),
        )
    };
    linked_in(&set, WAND)
}

/// The string form is checked alike, at `item` itself.
#[test]
fn an_item_string_that_differs_only_by_case_is_noted_at_item() {
    expect_at(
        &wand_linked(r#""item": "Minecraft:Bow""#, &[]),
        NOTE,
        INFO,
        &at("item"),
    );
}

/// The pack's own item resolves, byte for byte: no `minecraft:` is assumed, and a member that
/// does not bind is not looked up.
#[test]
fn a_pack_s_own_item_resolves_byte_for_byte_and_only_the_binding_member_is_looked_up() {
    let known = item("example:wand");
    let behavior = [("items/wand.json", known.as_str())];
    bedrock_addon_test_support::none_of_kind(
        &wand_linked(
            r#""item": {"example:wand": "1", "example:zzz": "1"}"#,
            &behavior,
        ),
        Kind::UnresolvedReference,
    );
    let bare = wand_linked(r#""item": "wand""#, &behavior);
    expect_at(&bare, NOTE, INFO, &at("item"));
    assert_eq!(
        references_of(&bare),
        // The hint names a missing namespace only when `minecraft:` makes a known item.
        [("item", "wand".to_owned(), None)]
    );
}
