//! The items a loot table names and the armour trims its `set_armor_trim` function names
//! (`src/pack/link/content/loot_item.rs`).

use bedrock_addon::diagnostic::Diagnostics;
use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, PackOrigin};

use super::common::loot::*;
use super::common::{NO_LINTS, hint, item, one, said, said_of, text};
use crate::link::common::{behavior_pack, hosted, stacks_from};

const KINDS: [&str; 1] = ["item"];

fn giving(name: &str) -> String {
    table(&format!(r#"{{"type": "item", "name": "{name}"}}"#))
}

#[test]
fn an_item_of_the_stack_of_the_game_or_of_an_older_version_resolves() {
    let gem = ("items/gem.json", &*item("demo:gem", ""));
    for name in [
        "demo:gem",
        "minecraft:stick",
        "stick",
        "minecraft:wool:14",
        // A name of an older version the game's own tables still use.
        "minecraft:appleEnchanted",
    ] {
        let found = link(&[(FILE, &giving(name)), gem]);
        assert_eq!(said(&found, &KINDS), [], "{name}");
    }
}

#[test]
fn an_item_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("item", "host:item")]);
    let found = linked(
        &[(FILE, &giving("host:item"))],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &KINDS), []);
}

/// Every block has an item of its name.
#[cfg(feature = "block_server")]
#[test]
fn a_block_of_the_stack_is_an_item() {
    let lamp = ("blocks/lamp.json", &*super::common::block("demo:lamp", ""));
    let found = link(&[(FILE, &giving("demo:lamp")), lamp]);
    assert_eq!(said(&found, &KINDS), []);
}

/// The game logs the line at level 3 and falls through to the entry's `functions`: the entry
/// is kept, a kept error.
// Without `block` a name outside `minecraft` may be a pack's block: not in view.
#[cfg(feature = "block_server")]
#[test]
fn an_item_nothing_defines_is_the_game_s_kept_error() {
    let found = linked(
        &[(FILE, &giving("demo:no_item"))],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            "pools/0/entries/0/name",
            "item",
            "demo:no_item"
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
        Some("bp 1")
    );
    assert_eq!(
        text(finding).as_deref(),
        Some("demo:no_item is not a valid item name.")
    );
}

/// Without the `block_server` feature a pack's blocks cannot be known: a name outside the
/// `minecraft` namespace that is no item may be a block's and is not told; a
/// `minecraft:` name that is no item is.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_family_only_a_minecraft_name_can_be_missing() {
    let found = link(&[(FILE, &giving("demo:no_item"))]);
    assert_eq!(said(&found, &KINDS), []);
    let found = link(&[(FILE, &giving("minecraft:not_an_item"))]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            "pools/0/entries/0/name",
            "item",
            "minecraft:not_an_item"
        )]
    );
}

/// A name of an older version is compared without case (the game's files write
/// `appleEnchanted` in a loot table and `appleenchanted` in an entity file, and the game's
/// registry holds the name in lower case); the fold is those names' alone.
// One list for every group, compared as the game does.
// Without `block` a name outside `minecraft` may be a pack's block: not in view.
#[cfg(feature = "block_server")]
#[test]
fn a_legacy_name_resolves_in_any_case_and_no_other_name_does() {
    for known in [
        "minecraft:wood",
        "minecraft:WOOD",
        "minecraft:planks",
        "minecraft:Planks",
        "minecraft:appleEnchanted",
        "minecraft:appleenchanted",
        // A name the game's entity files write, a recipe's and a trade table's: the
        // one list answers for every family.
        "minecraft:carrotOnAStick",
        "minecraft:boat",
        "minecraft:emptyMap",
    ] {
        let found = link(&[(FILE, &giving(known))]);
        assert_eq!(said(&found, &KINDS), [], "{known}");
    }
    for unknown in [
        // Written by the game's entity files alone and no name of the game: the game
        // logs "is not a valid item name" for it in a loot table.
        "minecraft:nautilusarmor",
        "minecraft:Stick",
        "minecraft:APPLE",
        "minecraft:appleenchanted_",
        "demo:wood",
    ] {
        let found = link(&[(FILE, &giving(unknown))]);
        assert_eq!(
            said(&found, &KINDS),
            [one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                "pools/0/entries/0/name",
                "item",
                unknown
            )],
            "{unknown}"
        );
    }
}

/// `minecraft:iron_pick` is no name of the game; the game's own
/// `loot_tables/entities/raider_drops.json` writes it as an entry's `name`, and only
/// there is it let through.
#[test]
fn a_name_only_the_game_s_loot_tables_write_is_let_through_in_an_entry() {
    let found = link(&[(FILE, &giving("minecraft:iron_pick"))]);
    assert_eq!(said(&found, &KINDS), [], "{found:#?}");
}

/// As the tool of a `match_tool` condition the name the game's loot tables write is told.
#[test]
fn a_name_only_the_game_s_loot_tables_write_is_told_as_a_tool() {
    let found = link(&[(FILE, &matching("minecraft:iron_pick"))]);
    let expected: Vec<_> = [
        "pools/0/conditions/0/item",
        "pools/0/entries/0/conditions/0/item",
        "pools/0/entries/1/functions/0/conditions/0/item",
    ]
    .into_iter()
    .map(|path| {
        one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            path,
            "item",
            "minecraft:iron_pick",
        )
    })
    .collect();
    assert_eq!(said(&found, &KINDS), expected);
}

fn matching(item: &str) -> String {
    format!(
        r#"{{"pools": [{{"rolls": 1, "conditions": [{{"condition": "match_tool", "item": "{item}"}}], "entries": [{{"type": "empty", "conditions": [{{"condition": "match_tool", "item": "{item}"}}]}}, {{"type": "item", "name": "minecraft:stick", "functions": [{{"function": "set_count", "count": 1, "conditions": [{{"condition": "match_tool", "item": "{item}"}}]}}]}}]}}]}}"#
    )
}

#[test]
fn a_tool_of_the_stack_or_of_the_game_resolves() {
    let gem = ("items/gem.json", &*item("demo:gem", ""));
    for name in ["demo:gem", "minecraft:shears", "shears"] {
        let found = link(&[(FILE, &matching(name)), gem]);
        assert_eq!(said(&found, &KINDS), [], "{name}");
    }
}

/// The conditions of a pool, of an entry and of a function are all read.
// Without `block` a name outside `minecraft` may be a pack's block: not in view.
#[cfg(feature = "block_server")]
#[test]
fn a_tool_nothing_defines_is_an_information_wherever_the_condition_is() {
    let found = link(&[(FILE, &matching("demo:no_tool"))]);
    let expected: Vec<_> = [
        "pools/0/conditions/0/item",
        "pools/0/entries/0/conditions/0/item",
        "pools/0/entries/1/functions/0/conditions/0/item",
    ]
    .into_iter()
    .map(|path| {
        one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            path,
            "item",
            "demo:no_tool",
        )
    })
    .collect();
    assert_eq!(said(&found, &KINDS), expected, "{found:#?}");
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "item")
        .unwrap();
    assert_eq!(text(finding), None);
}

#[test]
fn a_tool_nothing_defines_is_a_lint_left_out_without_the_lints() {
    let found = linked(
        &[(FILE, &matching("demo:no_tool"))],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(said(&found, &KINDS), []);
}

// ---- the trims of `set_armor_trim` ----------------------------------------------------------

const TRIM_KINDS: [&str; 2] = ["trim pattern", "trim material"];

fn trimmed(members: &str) -> String {
    table(&format!(
        r#"{{"type": "item", "name": "minecraft:diamond_chestplate", "functions": [{{"function": "set_armor_trim"{members}}}]}}"#
    ))
}

const FUNCTION: &str = "pools/0/entries/0/functions/0";

#[test]
fn every_trim_pattern_and_material_of_the_game_resolves() {
    for pattern in ["ward", "host", "flow", "bolt"] {
        for material in ["quartz", "copper", "resin"] {
            let file = trimmed(&format!(
                r#", "pattern": "{pattern}", "material": "{material}""#
            ));
            let found = link(&[(FILE, &file)]);
            assert_eq!(
                found
                    .iter()
                    .map(said_of)
                    .filter(|said| said.2 == FILE)
                    .collect::<Vec<_>>(),
                [],
                "{pattern} {material}"
            );
        }
    }
}

/// The game reads both names without a line, and at apply time there is only an internal
/// assertion: informations of ours.
#[test]
fn an_unknown_trim_name_is_an_information_with_the_name_of_another_case_as_its_hint() {
    use bedrock_addon::diagnostic::ReferenceHint;
    let file = trimmed(r#", "pattern": "Ward", "material": "obsidian""#);
    let found = linked(
        &[(FILE, &file)],
        LoadOptions::default(),
        LinkOptions::default(),
    );
    assert_eq!(
        said(&found, &TRIM_KINDS),
        [
            one(
                "core/unresolved_reference",
                Severity::Info,
                FILE,
                &format!("{FUNCTION}/pattern"),
                "trim pattern",
                "Ward"
            ),
            one(
                "core/unresolved_reference",
                Severity::Info,
                FILE,
                &format!("{FUNCTION}/material"),
                "trim material",
                "obsidian"
            ),
        ]
    );
    let hints: Vec<_> = found
        .iter()
        .filter(|finding| TRIM_KINDS.contains(&said_of(finding).4))
        .map(hint)
        .collect();
    assert_eq!(
        hints,
        [Some(ReferenceHint::CaseMismatch("ward".to_owned())), None]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "trim pattern")
        .unwrap();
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

/// The link findings of a trim function with the pattern `ward` and a pack the game ships
/// that redefines the pattern's template item as `template`. A `minecraft:` item that has no
/// data-driven definition of the game loads only in such a pack.
fn ward_redefined(template: &str) -> Diagnostics {
    let file = trimmed(r#", "pattern": "ward", "material": "copper""#);
    let pack = behavior_pack(1, &[(FILE, &file), ("items/ward.json", template)]);
    let set = stacks_from(
        vec![(pack, PackOrigin::Package)],
        vec![],
        LoadOptions::default(),
    );
    assert_eq!(
        set.behavior.items().len(),
        1,
        "the template item loads: {:#?}",
        set.behavior
            .items()
            .diagnostics()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    set.link()
}

/// The template filter of world start: a pattern whose template item a pack redefines without
/// the tag `minecraft:trim_templates` is no pattern of that world.
#[test]
fn a_trim_pattern_whose_template_item_lost_its_tag_is_unknown() {
    let untagged = item("minecraft:ward_armor_trim_smithing_template", "");
    let found = ward_redefined(&untagged);
    assert_eq!(
        said(&found, &TRIM_KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            &format!("{FUNCTION}/pattern"),
            "trim pattern",
            "ward"
        )],
        "{found:#?}"
    );
}

/// A pattern whose template item a pack redefines with the tag stays a pattern of the world.
#[test]
fn a_trim_pattern_whose_template_item_keeps_its_tag_resolves() {
    let tagged = item(
        "minecraft:ward_armor_trim_smithing_template",
        r#""minecraft:tags": {"tags": ["minecraft:trim_templates"]}"#,
    );
    let found = ward_redefined(&tagged);
    assert_eq!(said(&found, &TRIM_KINDS), [], "{found:#?}");
}

#[test]
fn an_empty_or_absent_trim_name_is_missing_once_per_member() {
    for members in ["", r#", "pattern": "", "material": """#] {
        let found = linked(
            &[(FILE, &trimmed(members))],
            LoadOptions::default(),
            LinkOptions::default(),
        );
        let told: Vec<_> = found
            .iter()
            .map(said_of)
            .filter(|said| said.2 == FILE)
            .map(|said| (said.0, said.1, said.3))
            .collect();
        assert_eq!(
            told,
            [
                (
                    "core/missing_required_field",
                    Severity::Info,
                    format!("{FUNCTION}/pattern")
                ),
                (
                    "core/missing_required_field",
                    Severity::Info,
                    format!("{FUNCTION}/material")
                ),
            ],
            "{members}"
        );
    }
    // One member present and known: only the other is missing.
    let found = link(&[(FILE, &trimmed(r#", "pattern": "ward""#))]);
    let told: Vec<_> = found
        .iter()
        .map(said_of)
        .filter(|said| said.2 == FILE)
        .map(|said| (said.0, said.3))
        .collect();
    assert_eq!(
        told,
        [(
            "core/missing_required_field",
            format!("{FUNCTION}/material")
        )]
    );
}

fn world(major: u16, minor: u16, patch: u16) -> LoadOptions {
    use bedrock_addon::version::{BaseGameVersion, SemVersion};
    LoadOptions {
        base_game_version: BaseGameVersion::new(SemVersion::new(major, minor, patch)),
        ..LoadOptions::default()
    }
}

/// A trim function that names the pattern `spiral`, which the game does not have, and no
/// material.
fn spiral() -> String {
    trimmed(r#", "pattern": "spiral""#)
}

/// What the findings in the loot table file say: the code, the severity and the JSON path.
fn in_table(found: &Diagnostics) -> Vec<(&'static str, Severity, String)> {
    found
        .iter()
        .map(said_of)
        .filter(|said| said.2 == FILE)
        .map(|said| (said.0, said.1, said.3))
        .collect()
}

/// Below the world gate trims do not exist: the function has no effect and its names are
/// not looked up.
#[test]
fn below_1_20_a_trim_function_has_no_effect_and_its_names_are_not_looked_up() {
    let found = linked(
        &[(FILE, &spiral())],
        world(1, 19, 80),
        LinkOptions::default(),
    );
    assert_eq!(
        in_table(&found),
        [("core/no_effect", Severity::Info, FUNCTION.to_owned())]
    );
}

#[test]
fn below_1_20_a_trim_function_s_no_effect_is_a_lint_left_out_without_the_lints() {
    let found = linked(&[(FILE, &spiral())], world(1, 19, 80), NO_LINTS);
    assert_eq!(in_table(&found), []);
}

/// From base-game version 1.20.0 trims exist and the names are looked up.
#[test]
fn from_1_20_the_names_of_a_trim_function_are_looked_up() {
    let found = linked(
        &[(FILE, &spiral())],
        world(1, 20, 0),
        LinkOptions::default(),
    );
    assert_eq!(
        in_table(&found),
        [
            (
                "core/unresolved_reference",
                Severity::Info,
                format!("{FUNCTION}/pattern")
            ),
            (
                "core/missing_required_field",
                Severity::Info,
                format!("{FUNCTION}/material")
            ),
        ]
    );
}
