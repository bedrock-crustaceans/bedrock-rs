//! The types of a pack's group: what each type holds, which type a block belongs to, and
//! which definition wins within one pack.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};

use super::{bl, tg, ty};
use crate::common::{
    block, block_of, clean, describe, file, fixture_group, found, group, tag, tag_of,
};

#[test]
fn a_block_no_registry_knows_stays_in_the_loaded_type() {
    // The lookup of the block is the link pass's (`link.rs`).
    let poi = fixture_group("unknown_block");
    let forge = poi.types.get(&ty("test:forge")).expect("the type loads");
    assert_eq!(forge.blocks, [bl("test:not_a_block"), bl("minecraft:bell")]);
    assert_eq!(
        poi.type_of_block(&bl("minecraft:bell")),
        Some(&ty("test:forge"))
    );
    clean(&poi);
}

#[test]
fn a_type_of_only_unknown_blocks_loads_without_a_no_blocks_info() {
    // The lookup of the block is the link pass's (`link.rs`).
    let poi = fixture_group("all_blocks_unknown");
    let forge = poi.types.get(&ty("test:forge")).expect("the type loads");
    assert_eq!(forge.blocks, [bl("test:not_a_block")]);
    assert_eq!(
        found(&poi, "core/poi_no_blocks").len(),
        0,
        "the document's list was not empty"
    );
    clean(&poi);
}

#[test]
fn two_definitions_in_one_pack_the_later_file_wins_with_the_same_info() {
    let poi = group(&[
        (
            "poi/blocks/a.json",
            &block_of("test:forge", r#""tickets": 1,"#, r#"["minecraft:anvil"]"#),
        ),
        (
            "poi/blocks/b.json",
            &block_of("test:forge", r#""tickets": 2,"#, r#"["minecraft:anvil"]"#),
        ),
    ]);
    assert_eq!(poi.types.get(&ty("test:forge")).unwrap().tickets(), 2);
    let all: Vec<&Diagnostic> = poi.diagnostics().collect();
    assert_eq!(all.len(), 1, "{}", describe(poi.diagnostics()));
    assert!(matches!(all[0].code.id(), "core/shadowed_definition"));
    assert_eq!(all[0].severity, Severity::Info);
    assert_eq!(file(all[0]), Some("poi/blocks/a.json"));
}

#[test]
fn types_with_different_blocks_claim_nothing_twice() {
    let poi = group(&[
        (
            "poi/blocks/a.json",
            &block_of("test:a", "", r#"["minecraft:anvil", "minecraft:bell"]"#),
        ),
        (
            "poi/blocks/b.json",
            &block_of("test:b", "", r#"["minecraft:lectern"]"#),
        ),
    ]);
    clean(&poi);
    assert_eq!(
        poi.type_of_block(&bl("minecraft:bell")),
        Some(&ty("test:a"))
    );
    assert_eq!(
        poi.type_of_block(&bl("minecraft:lectern")),
        Some(&ty("test:b"))
    );
    assert_eq!(poi.type_of_block(&bl("minecraft:barrel")), None);
}

#[test]
fn the_minecraft_namespace_is_allowed_in_a_user_pack() {
    let poi = fixture_group("vanilla_meeting");
    assert!(poi.types.contains(&ty("minecraft:meeting")));
    clean(&poi);
    let tag = group(&[("poi/tags/village.json", &tag_of("minecraft:village", ""))]);
    assert!(tag.tags.contains(&tg("minecraft:village")));
    clean(&tag);
}

/// The claim is reported at the entry that made it, not at the list's first.
#[test]
fn a_claimed_block_is_reported_at_its_own_entry() {
    let poi = group(&[
        (
            "poi/blocks/a.json",
            &block_of("test:a", "", r#"["minecraft:anvil"]"#),
        ),
        (
            "poi/blocks/b.json",
            &block_of(
                "test:b",
                "",
                r#"["minecraft:bell", "minecraft:lectern", "minecraft:anvil"]"#,
            ),
        ),
    ]);
    let claimed: Vec<String> = poi
        .diagnostics()
        .filter(|d| d.code.id() == "core/poi_block_claimed_twice")
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(claimed, ["minecraft:poi_block/blocks/2"]);
}

#[test]
fn rejected_files_are_listed_by_the_group_and_by_their_registry() {
    let poi = group(&[
        (
            "poi/blocks/bad_type.json",
            &block(r#"{"description": {"identifier": "test:t"}}"#),
        ),
        ("poi/tags/bad_tag.json", &tag(r#"{"description": {}}"#)),
        (
            "poi/blocks/neither.json",
            r#"{"format_version": "1.26.40", "minecraft:poi": {}}"#,
        ),
        ("poi/blocks/empty.json", ""),
    ]);
    // A file of `poi/blocks` that holds no type is the type loader's rejection.
    assert_eq!(poi.types.rejected().len(), 3);
    assert_eq!(poi.tags.rejected().len(), 1);
    let mut all: Vec<&str> = poi.rejected().map(|r| r.origin.path.as_str()).collect();
    all.sort_unstable();
    assert_eq!(
        all,
        [
            "poi/blocks/bad_type.json",
            "poi/blocks/empty.json",
            "poi/blocks/neither.json",
            "poi/tags/bad_tag.json"
        ]
    );
}

#[test]
fn in_one_pack_the_later_file_takes_a_block_whatever_the_type_name() {
    let anvil = r#"["minecraft:anvil"]"#;
    let poi = group(&[
        ("poi/blocks/1.json", &block_of("test:z", "", anvil)),
        ("poi/blocks/2.json", &block_of("test:y", "", anvil)),
    ]);
    assert_eq!(
        poi.type_of_block(&bl("minecraft:anvil")),
        Some(&ty("test:y"))
    );
}
