//! The references of an item to other items, the item a resource pack defines, a pack's own
//! trim template and the catalogue's placement of an item (`src/pack/link/content/item.rs`), and
//! what the other item rules tell when their family is off.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::item::*;
use super::common::{NO_LINTS, item, one, said, said_of, text};
use crate::link::common::{hosted, stacks_of, unloaded_pack};

/// A resource-pack item of the legacy format.
fn client_item(id: &str) -> String {
    format!(
        r#"{{"format_version": "1.10", "minecraft:item": {{"description": {{"identifier": "{id}"}}, "components": {{"minecraft:icon": "stick"}}}}}}"#
    )
}

const ITEM_KINDS: [&str; 1] = ["item"];

#[test]
fn a_resource_pack_item_a_behaviour_pack_or_the_game_defines_is_not_told() {
    let found = link(
        &[("items/twin.json", &item("demo:twin", ""))],
        &[
            ("items/twin.json", &client_item("demo:twin")),
            ("items/apple.json", &client_item("minecraft:apple")),
        ],
    );
    assert_eq!(said(&found, &ITEM_KINDS), [], "{found:#?}");
}

#[test]
fn a_resource_pack_item_the_host_says_the_game_has_is_not_told() {
    let host = hosted(&[("item", "host:item")]);
    let found = linked(
        &[],
        &[("items/host.json", &client_item("host:item"))],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &ITEM_KINDS), []);
}

/// The game logs the line at level 3 and skips the item: the resource pack's definition
/// is dropped and the load goes on, a kept error.
#[test]
fn a_resource_pack_item_no_behaviour_pack_defines_is_the_game_s_kept_error() {
    let found = linked(
        &[("items/twin.json", &item("demo:twin", ""))],
        &[
            ("items/lone.json", &client_item("demo:lone")),
            ("items/twin.json", &client_item("demo:twin")),
        ],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(
        said(&found, &ITEM_KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            "items/lone.json",
            "minecraft:item/description/identifier",
            "item",
            "demo:lone"
        )]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "item")
        .unwrap();
    assert!(finding.kept, "{finding:?}");
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("rp 2")
    );
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "Resource pack has item definitions not found in the behavior pack. Item 'demo:lone' is being ignored."
        )
    );
}

/// A block of the stack is no behaviour-pack item definition: the rule asks for the item
/// definition itself.
#[cfg(feature = "block_server")]
#[test]
fn a_block_of_the_same_name_is_no_item_definition() {
    let found = link(
        &[("blocks/lamp.json", &super::common::block("demo:lamp", ""))],
        &[("items/lamp.json", &client_item("demo:lamp"))],
    );
    assert_eq!(
        said(&found, &ITEM_KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            "items/lamp.json",
            "minecraft:item/description/identifier",
            "item",
            "demo:lamp"
        )],
        "{found:#?}"
    );
}

/// Vanilla refuses a resource-pack item of 1.16.100 or later when it reads the file; such a
/// file is not an ignored definition.
#[test]
fn a_resource_pack_item_of_the_component_format_is_not_this_rule_s() {
    let found = link(&[], &[("items/lone.json", &item("demo:lone", ""))]);
    assert_eq!(said(&found, &ITEM_KINDS), [], "{found:#?}");
}

/// The world of a resource pack whose one legacy item file is indexed and not resident.
fn unloaded_item() -> bedrock_addon::pack::StackSet {
    let lone = client_item("demo:lone");
    let resources = unloaded_pack(2, "resources", &[("items/lone.json", lone.as_bytes())]);
    stacks_of(Vec::new(), vec![resources], LoadOptions::default())
}

/// A file that is not resident cannot be read by a pure pass: it is told once, as an
/// information, and not judged.
#[test]
fn a_resource_pack_item_that_is_not_loaded_is_not_judged() {
    let found = unloaded_item().link();
    assert_eq!(said(&found, &ITEM_KINDS), []);
    let not_loaded: Vec<_> = found
        .iter()
        .filter(|finding| finding.code.id() == "core/file_not_loaded")
        .map(|finding| {
            let said = said_of(finding);
            (said.1, said.2)
        })
        .collect();
    assert_eq!(not_loaded, [(Severity::Info, "items/lone.json".to_owned())]);
}

/// The information of a file that is not loaded is a lint.
#[test]
fn a_resource_pack_item_that_is_not_loaded_is_skipped_in_silence_without_the_lints() {
    assert_eq!(unloaded_item().link_with(&NO_LINTS).len(), 0);
}

/// Of two resource packs with the same file, the upper one's is the one the game reads.
#[test]
fn of_two_resource_packs_with_the_file_the_upper_one_is_read() {
    use crate::link::common::resource_pack;
    let upper = resource_pack(2, &[("items/a.json", &client_item("demo:upper"))]);
    let lower = resource_pack(3, &[("items/a.json", &client_item("demo:lower"))]);
    let found = stacks_of(Vec::new(), vec![upper, lower], LoadOptions::default()).link();
    assert_eq!(
        said(&found, &ITEM_KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            "items/a.json",
            "minecraft:item/description/identifier",
            "item",
            "demo:upper"
        )]
    );
}

#[cfg(not(feature = "entity_server"))]
#[test]
fn without_the_entity_family_no_entity_of_an_item_is_told() {
    let file = wand(r#""minecraft:entity_placer": {"entity": "demo:nobody"}"#);
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &["entity"]), []);
}

#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_family_no_block_of_an_item_is_told() {
    let file = wand(
        r#""minecraft:block_placer": {"block": "demo:none", "use_on": ["demo:none"]}, "minecraft:digger": {"destroy_speeds": [{"block": "demo:none", "speed": 2}]}"#,
    );
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &["block", "block state"]), []);
}

#[cfg(feature = "block_server")]
const DESCRIBED: &str = r#""minecraft:durability": {"max_durability": 10}, "minecraft:max_stack_size": 1,
    "minecraft:use_modifiers": {"use_duration": 1.0},
    "minecraft:repairable": {"repair_items": [{"items": ["minecraft:stick", "demo:none_a", {"tags": "q.any_tag('demo:no_tag')"}], "repair_amount": 1}]},
    "minecraft:shooter": {"ammunition": [{"item": "minecraft:arrow"}, {"item": {"name": "demo:none_b"}}]},
    "minecraft:food": {"using_converts_to": "demo:none_c"},
    "minecraft:storage_item": {"max_slots": 4, "allowed_items": ["minecraft:stick", "demo:none_d"], "banned_items": ["demo:none_e", "demo:gem"]}"#;

// Without `block` a name outside `minecraft` may be a pack's block: not in view.
#[cfg(feature = "block_server")]
#[test]
fn the_item_descriptors_of_an_item_are_resolved() {
    let gem = ("items/gem.json", &*item("demo:gem", ""));
    let found = linked(
        &[(FILE, &wand(DESCRIBED)), gem],
        &[],
        LoadOptions::default(),
        NO_LINTS,
    );
    let expected: Vec<_> = [
        ("minecraft:repairable/repair_items/0/items/1", "demo:none_a"),
        ("minecraft:shooter/ammunition/1/item/name", "demo:none_b"),
        ("minecraft:food/using_converts_to", "demo:none_c"),
        ("minecraft:storage_item/banned_items/0", "demo:none_e"),
        ("minecraft:storage_item/allowed_items/1", "demo:none_d"),
    ]
    .into_iter()
    .map(|(path, id)| {
        one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            &format!("{COMPONENTS}/{path}"),
            "item",
            id,
        )
    })
    .collect();
    assert_eq!(said(&found, &ITEM_KINDS), expected, "{found:#?}");
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "item")
        .unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "-> components -> minecraft:repairable -> repair_items[0] -> items[1]:  Missing referenced asset demo:none_a"
        )
    );
}

#[test]
fn an_item_name_of_an_older_version_resolves() {
    // The game's own bundles ban `minecraft:shulker_box`.
    let file = wand(
        r#""minecraft:max_stack_size": 1, "minecraft:storage_item": {"banned_items": ["minecraft:shulker_box"]}"#,
    );
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &ITEM_KINDS), [], "{found:#?}");
}

#[test]
fn an_item_the_host_says_the_game_has_resolves() {
    let file = wand(r#""minecraft:food": {"using_converts_to": "host:bowl"}"#);
    let host = hosted(&[("item", "host:bowl")]);
    let found = linked(&[(FILE, &file)], &[], host, LinkOptions::default());
    assert_eq!(said(&found, &ITEM_KINDS), []);
}

/// The list of trim patterns is the game's: an item a pack tags `minecraft:trim_templates` is
/// never a template.
#[test]
fn a_pack_item_tagged_as_a_trim_template_has_no_effect() {
    let tagged = item(
        "demo:spiral_template",
        r#""minecraft:tags": {"tags": ["demo:shiny", "minecraft:trim_templates"]}"#,
    );
    // The game's pattern list is compiled in; its lookup has only an internal assertion: no
    // line, an information of ours.
    let found = linked(
        &[("items/spiral.json", &tagged)],
        &[],
        LoadOptions::default(),
        LinkOptions::default(),
    );
    let told: Vec<_> = found
        .iter()
        .map(said_of)
        .map(|said| (said.0, said.1, said.2, said.3))
        .collect();
    assert_eq!(
        told,
        [(
            "core/no_effect",
            Severity::Info,
            "items/spiral.json".to_owned(),
            format!("{COMPONENTS}/minecraft:tags")
        )]
    );
    let finding = found.iter().next().unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
    assert_eq!(text(finding), None);
}

/// Another tag is no trim content.
#[test]
fn a_pack_item_tagged_with_another_tag_is_no_trim_template() {
    let other = item(
        "demo:spiral_template",
        r#""minecraft:tags": {"tags": ["demo:shiny", "minecraft:trim_template"]}"#,
    );
    let found = link(&[("items/spiral.json", &other)], &[]);
    assert_eq!(
        found
            .iter()
            .filter(|finding| finding.code.id() == "core/no_effect")
            .count(),
        0
    );
}

/// A trigger of an item names an event of the item's own `events`: the load checks it
/// (the item family's `item::rules::references`), the link pass tells nothing of it.
#[test]
fn a_trigger_that_names_no_event_of_the_item_is_not_told_by_the_link_pass() {
    let file = r#"{"format_version": "1.20.40", "minecraft:item": {"description": {"identifier": "demo:wand"},
        "components": {"minecraft:digger": {"destroy_speeds": [{"block": "minecraft:stone", "speed": 2, "on_dig": {"event": "demo:missing"}}], "on_dig": {"event": "demo:there"}}},
        "events": {"demo:there": {}}}}"#;
    let found = link(&[(FILE, file)], &[]);
    assert_eq!(said(&found, &["event"]), []);
}

/// A custom component is the scripts' to register; a cooldown category, a display name and a
/// tag name nothing a pack defines. The link pass tells nothing of them.
#[test]
fn the_link_pass_tells_nothing_of_an_item_s_custom_component_cooldown_category_name_and_tag() {
    let file = wand(
        r#""demo:no_such_component": {"item": "demo:none"}, "minecraft:cooldown": {"category": "demo_no_category", "duration": 1.0}, "minecraft:display_name": {"value": "item.demo.no_key"}, "minecraft:tags": {"tags": ["demo:no_tag"]}"#,
    );
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}

/// The repair items of a legacy `repair_items` list whose entries all read: the link pass tells the
/// names no item has at the file's own index of the entry and of the name.
#[cfg(feature = "block_server")]
#[test]
fn a_repair_item_of_a_legacy_list_is_at_the_index_of_the_file() {
    const ALLOW_LISTED: u128 = 0xda09_e399_6f5e_4287_a013_4cf1_3de3_2166;

    const REPAIR: &str = "minecraft:item/components/minecraft:repairable/repair_items";

    let file = r#"{"format_version": "1.16.100", "minecraft:item": {"description": {"identifier": "demo:wand"},
        "components": {"minecraft:durability": {"max_durability": 10}, "minecraft:max_stack_size": 1,
        "minecraft:repairable": {"repair_items": [
            {"items": ["minecraft:stick"], "repair_amount": 1},
            {"items": ["minecraft:stick", "demo:none_a"], "repair_amount": 1},
            {"items": ["demo:none_b"], "repair_amount": 1}]}}}}"#;
    let pack = crate::link::common::behavior_pack(ALLOW_LISTED, &[(FILE, file)]);
    let set = stacks_of(vec![pack], Vec::new(), LoadOptions::default());
    let items = set.behavior.items();
    let rejected: Vec<String> = items.diagnostics().map(ToString::to_string).collect();
    let item = items
        .iter()
        .next()
        .unwrap_or_else(|| panic!("{rejected:#?}"))
        .1;
    let held = item
        .components
        .get::<bedrock_addon::families::item::component::Repairable>()
        .map(|repairable| repairable.repair_items.len());
    assert_eq!(held, Some(3), "{:#?}", item.diagnostics());
    let found = set.link_with(&NO_LINTS);
    let told: Vec<(String, String)> = said(&found, &ITEM_KINDS)
        .into_iter()
        .map(|said| (said.3, said.5))
        .collect();
    assert_eq!(
        told,
        [
            (format!("{REPAIR}/1/items/1"), "demo:none_a".to_owned()),
            (format!("{REPAIR}/2/items/0"), "demo:none_b".to_owned()),
        ],
        "{found:#?}"
    );
}

/// The link findings of an item whose food converts to `demo:wisp_spawn_egg`, beside the
/// entity `demo:wisp`, spawnable or not.
#[cfg(all(feature = "entity_server", feature = "block_server"))]
fn wisp_egg(spawnable: bool) -> bedrock_addon::diagnostic::Diagnostics {
    let entity = format!(
        r#"{{"format_version": "1.21.0", "minecraft:entity": {{"description": {{"identifier": "demo:wisp", "is_spawnable": {spawnable}}}, "components": {{}}}}}}"#
    );
    let wand = wand(r#""minecraft:food": {"using_converts_to": "demo:wisp_spawn_egg"}"#);
    link(&[(FILE, &wand), ("entities/wisp.json", &entity)], &[])
}

/// The game makes a spawn egg item for each spawnable entity a pack defines
/// (`is_spawnable`), so an item reference to it resolves.
#[cfg(all(feature = "entity_server", feature = "block_server"))]
#[test]
fn the_spawn_egg_of_a_spawnable_entity_of_the_stack_is_an_item() {
    let found = wisp_egg(true);
    assert_eq!(said(&found, &ITEM_KINDS), [], "{found:#?}");
}

/// An entity that is not spawnable has no spawn egg.
#[cfg(all(feature = "entity_server", feature = "block_server"))]
#[test]
fn an_entity_that_is_not_spawnable_has_no_spawn_egg() {
    let found = wisp_egg(false);
    assert_eq!(
        said(&found, &ITEM_KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            &format!("{COMPONENTS}/minecraft:food/using_converts_to"),
            "item",
            "demo:wisp_spawn_egg"
        )],
        "{found:#?}"
    );
}

/// The placement of the items in the crafting catalogue against their own definitions: the
/// catalogue family's checker, run by this rule over the stack's items.
#[cfg(feature = "crafting_catalog")]
mod catalogue {
    use bedrock_addon::diagnostic::Severity;

    use crate::link::content::common::NO_LINTS;
    use crate::link::content::common::catalog::*;

    #[test]
    fn an_item_placed_where_its_definition_says_or_without_a_category_is_not_told() {
        for menu in [
            None,
            Some(r#"{"category": "construction"}"#),
            Some(r#"{"category": "construction", "group": "demo:gems"}"#),
        ] {
            let files = [
                (FILE, &*catalog(r#"{"name": "demo:gems"}"#, r#""demo:gem""#)),
                ("items/gem.json", &*item("demo:gem", menu)),
            ];
            let found = link(&files, &[], NO_LINTS);
            assert_eq!(told(&found), [], "{menu:?}");
        }
    }

    #[test]
    fn an_item_placed_outside_its_own_category_and_group_is_the_game_s_two_warnings() {
        let files = [
            (FILE, &*catalog(r#"{"name": "demo:gems"}"#, r#""demo:gem""#)),
            (
                "items/gem.json",
                &*item(
                    "demo:gem",
                    Some(r#"{"category": "nature", "group": "demo:stones"}"#),
                ),
            ),
        ];
        // Warnings: told without the lints too.
        let found = link(&files, &[], NO_LINTS);
        assert_eq!(
            told(&found),
            [
                (
                    "crafting_catalog/category_mismatch",
                    Severity::Warning,
                    format!("{GROUP}/items/0"),
                    "The item demo:gem was created with the category set to 'nature', and is now being set to 'construction'".to_owned()
                ),
                (
                    "crafting_catalog/group_mismatch",
                    Severity::Warning,
                    format!("{GROUP}/items/0"),
                    "The item demo:gem was created with the group set to 'demo:stones', but is now being set to 'demo:gems'".to_owned()
                ),
            ]
        );
        let finding = found.iter().next().unwrap();
        assert_eq!(
            finding
                .location
                .pack
                .as_ref()
                .map(bedrock_addon::pack::PackRef::name),
            Some("bp 1")
        );
    }

    /// An item of the `minecraft` namespace is the game's: where the game's own catalogue
    /// places it is not held to its definition, which the game's pack gives another category
    /// and group.
    #[test]
    fn a_minecraft_item_in_another_group_is_not_told() {
        let base = [
            (
                FILE,
                r#"{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {"categories": [{"category_name": "nature", "groups": [{"group_identifier": {"name": "custom:g"}, "items": ["minecraft:stone"]}]}]}}"#,
            ),
            (
                "items/stone.json",
                &*item(
                    "minecraft:stone",
                    Some(r#"{"category": "construction", "group": "custom:other"}"#),
                ),
            ),
        ];
        let found = link_over(&base, &[], &[], NO_LINTS);
        assert_eq!(told(&found), []);
    }
}
