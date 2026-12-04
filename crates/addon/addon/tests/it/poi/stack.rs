//! What the pack stack decides for the POI group: which pack's definition wins, which type
//! takes a block, how the documents of one tag in different packs are merged, and the
//! experiment gate per pack.

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Severity};
use bedrock_addon::families::poi::Poi;
use bedrock_addon::id::{BlockId, PoiTagId, PoiTypeId};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackStack};

use super::common::{block_of, describe, tag_of};
use super::stacks::{fixture_stack, pack, stack, stack_with};

/// A type identifier.
fn ty(text: &str) -> PoiTypeId {
    PoiTypeId::parse(text)
}

/// A tag identifier.
fn tg(text: &str) -> PoiTagId {
    PoiTagId::parse(text)
}

/// A block identifier.
fn bl(text: &str) -> BlockId {
    BlockId::parse(text)
}

/// The identifiers of `ids`, sorted.
fn sorted<K: bedrock_addon::id::Kind>(ids: &[bedrock_addon::id::Id<K>]) -> Vec<&str> {
    let mut out: Vec<&str> = ids.iter().map(bedrock_addon::id::Id::as_str).collect();
    out.sort_unstable();
    out
}

/// A type document of `blocks` (a JSON array) carrying `tags` (a JSON array).
fn tagged(identifier: &str, blocks: &str, tags: &str) -> String {
    block_of(identifier, "", &format!(r#"{blocks}, "tags": {tags}"#))
}

/// Requires the group to have no finding at all.
#[track_caller]
fn clean(poi: &Poi) {
    assert_eq!(
        poi.diagnostics().count(),
        0,
        "{}",
        describe(poi.diagnostics())
    );
}

/// The findings of the group named `code`.
fn found<'a>(poi: &'a Poi, code: &str) -> Vec<&'a Diagnostic> {
    poi.diagnostics().filter(|d| d.code.id() == code).collect()
}

/// The file of a finding.
fn file(finding: &Diagnostic) -> Option<&str> {
    finding
        .location
        .path
        .as_ref()
        .map(bedrock_addon::storage::PackPath::as_str)
}

/// The name a finding's reference detail carries.
fn referenced(finding: &Diagnostic) -> Option<(&'static str, &str)> {
    match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => Some((kind, id.as_str())),
        _ => None,
    }
}

/// A stack of one user pack of `files`, the experiment on.
fn one_pack(files: &[(&str, &str)]) -> PackStack<Behavior> {
    stack(vec![pack(10, files)])
}

#[test]
fn the_gate_reports_once_per_pack_at_its_first_file() {
    let forge = block_of("test:forge", "", r#"["minecraft:anvil"]"#);
    let civic = tag_of("test:civic", "");
    let top = pack(
        10,
        &[
            ("poi/blocks/b.json", &forge),
            ("poi/tags/a.json", &civic),
            ("poi/blocks/sub/c.json", &forge),
        ],
    );
    let low = pack(20, &[("poi/tags/z.json", &civic)]);
    let bare = pack(30, &[("blocks/x.json", "{}")]);
    let stack = stack_with(vec![top, low, bare], LoadOptions::default());
    let poi = stack.poi();
    let infos = found(poi, "core/missing_toggles");
    assert_eq!(
        poi.diagnostics().count(),
        2,
        "{}",
        describe(poi.diagnostics())
    );
    let mut places: Vec<(Option<usize>, Option<&str>)> = infos
        .iter()
        .map(|d| {
            (
                d.location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon::pack::PackRef::index),
                file(d),
            )
        })
        .collect();
    places.sort();
    assert_eq!(
        places,
        [
            (Some(0), Some("poi/blocks/b.json")),
            (Some(1), Some("poi/tags/z.json"))
        ],
        "one per pack with POI files, at the first in walk order"
    );
    assert!(infos.iter().all(|d| d.severity == Severity::Info));
}

#[test]
fn the_higher_pack_wins_a_shadowed_type() {
    let stack = fixture_stack("shadowed_type");
    let poi = stack.poi();
    let forge = poi.types.get(&ty("test:forge")).expect("the type loads");
    assert_eq!(forge.tickets(), 2, "the high-priority pack's");
    assert_eq!(forge.origin().pack.index(), Some(0));
    assert_eq!(poi.types.len(), 1);
    let all: Vec<&Diagnostic> = poi.diagnostics().collect();
    assert_eq!(all.len(), 1, "{}", describe(poi.diagnostics()));
    assert!(matches!(all[0].code.id(), "core/shadowed_definition"));
    assert_eq!(all[0].severity, Severity::Info);
    assert_eq!(
        all[0]
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(1),
        "at the definition that lost"
    );
}

#[test]
fn a_shadowed_types_blocks_and_tags_are_released() {
    // Vanilla's 1.26.20 registry keeps the earlier registration's blocks mapped to the reused
    // id; ours releases them with the shadowed document.
    let low = pack(
        20,
        &[(
            "poi/blocks/forge.json",
            &tagged("test:forge", r#"["minecraft:anvil"]"#, r#"["test:old"]"#),
        )],
    );
    let top = pack(
        10,
        &[(
            "poi/blocks/forge.json",
            &tagged("test:forge", r#"["minecraft:bell"]"#, r#"["test:new"]"#),
        )],
    );
    let stack = stack(vec![top, low]);
    let poi = stack.poi();
    assert_eq!(poi.type_of_block(&bl("minecraft:anvil")), None, "released");
    assert_eq!(
        poi.type_of_block(&bl("minecraft:bell")),
        Some(&ty("test:forge"))
    );
    assert!(!poi.contains_tag(&tg("test:old")), "its tags go with it");
    assert_eq!(poi.members(&tg("test:new")), [ty("test:forge")]);
}

#[test]
fn a_block_claimed_by_two_types_goes_to_the_one_loaded_later() {
    let stack = fixture_stack("block_claimed_twice");
    let poi = stack.poi();
    let anvil = bl("minecraft:anvil");
    assert_eq!(poi.type_of_block(&anvil), Some(&ty("test:b")));
    assert!(poi.types.contains(&ty("test:a")) && poi.types.contains(&ty("test:b")));
    let all: Vec<&Diagnostic> = poi.diagnostics().collect();
    assert_eq!(all.len(), 1, "{}", describe(poi.diagnostics()));
    assert!(matches!(all[0].code.id(), "core/poi_block_claimed_twice"));
    assert_eq!(all[0].severity, Severity::Info);
    // It names both types: it is at the one that took the block and carries the other.
    assert_eq!(file(all[0]), Some("poi/blocks/b.json"));
    assert_eq!(
        all[0]
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(0)
    );
    assert_eq!(
        all[0].location.json_path.to_string(),
        "minecraft:poi_block/blocks/0"
    );
    assert_eq!(referenced(all[0]), Some(("poi type", "test:a")));
}

#[test]
fn an_overriding_definition_claims_its_blocks_when_it_is_loaded() {
    let anvil = r#"["minecraft:anvil"]"#;
    // Low: `a` then `b` (b holds the anvil). High: `a` again, loaded after both.
    let low = pack(
        20,
        &[
            ("poi/blocks/a.json", &block_of("test:a", "", anvil)),
            ("poi/blocks/b.json", &block_of("test:b", "", anvil)),
        ],
    );
    let top = pack(10, &[("poi/blocks/a.json", &block_of("test:a", "", anvil))]);
    let stack = stack(vec![top, low]);
    let poi = stack.poi();
    assert_eq!(
        poi.type_of_block(&bl("minecraft:anvil")),
        Some(&ty("test:a"))
    );
    let claimed = found(poi, "core/poi_block_claimed_twice");
    assert_eq!(claimed.len(), 1, "{}", describe(poi.diagnostics()));
    assert_eq!(
        claimed[0]
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(0)
    );
    assert_eq!(referenced(claimed[0]), Some(("poi type", "test:b")));
}

#[test]
fn the_documents_of_one_tag_in_two_packs_are_unioned_higher_pack_first() {
    let stack = fixture_stack("tag_union");
    let poi = stack.poi();
    let t = tg("test:t");
    let document = poi.tags.get(&t).expect("the tag loads");
    assert_eq!(
        document.parents(),
        [tg("test:p2"), tg("test:p1")],
        "both packs' parents, the higher pack's first"
    );
    assert_eq!(sorted(poi.parents(&t)), ["test:p1", "test:p2"]);
    assert_eq!(poi.children(&tg("test:p1")), std::slice::from_ref(&t));
    assert_eq!(poi.children(&tg("test:p2")), [t]);
    clean(poi);
}

#[test]
fn the_determinism_fragment_is_one_valid_document_per_root_type() {
    let read =
        |name: &str| super::common::determinism_fixture(&format!("behavior_pack/poi/{name}.json"));
    let stack = one_pack(&[
        (
            "poi/blocks/determinism_type.json",
            &read("blocks/determinism_type"),
        ),
        (
            "poi/tags/determinism_tag.json",
            &read("tags/determinism_tag"),
        ),
    ]);
    let poi = stack.poi();
    assert_eq!((poi.types.len(), poi.tags.len()), (1, 1));
    assert_eq!(
        poi.members(&tg("determinism:smithy")),
        [ty("determinism:forge")]
    );
    clean(poi);
}

/// A document's own findings carry its pack and its file, for a
/// loaded document and for a rejected one.
#[test]
fn a_documents_findings_carry_its_pack_and_file() {
    let low = super::stacks::pack(
        20,
        &[("poi/blocks/empty.json", &block_of("test:empty", "", "[]"))],
    );
    let top = super::stacks::pack(
        10,
        &[(
            "poi/blocks/bad.json",
            &block_of("forge", "", r#"["minecraft:anvil"]"#),
        )],
    );
    let stack = super::stacks::stack(vec![top, low]);
    let mut found: Vec<(&str, Option<usize>, Option<&str>)> = stack
        .poi()
        .diagnostics()
        .map(|d| {
            (
                d.code.id(),
                d.location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon::pack::PackRef::index),
                d.location
                    .path
                    .as_ref()
                    .map(bedrock_addon::storage::PackPath::as_str),
            )
        })
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            ("core/invalid_value", Some(0), Some("poi/blocks/bad.json")),
            ("core/poi_no_blocks", Some(1), Some("poi/blocks/empty.json")),
            ("poi/failed_to_load", Some(0), Some("poi/blocks/bad.json")),
        ]
    );
}

#[test]
fn a_block_goes_to_the_type_of_the_higher_pack_whatever_its_name() {
    let anvil = r#"["minecraft:anvil"]"#;
    // The higher pack is loaded last: its `test:a` takes the block from the lower `test:b`.
    let top = pack(10, &[("poi/blocks/a.json", &block_of("test:a", "", anvil))]);
    let low = pack(20, &[("poi/blocks/b.json", &block_of("test:b", "", anvil))]);
    let stack = stack(vec![top, low]);
    assert_eq!(
        stack.poi().type_of_block(&bl("minecraft:anvil")),
        Some(&ty("test:a"))
    );
    let claimed = found(stack.poi(), "core/poi_block_claimed_twice");
    assert_eq!(claimed.len(), 1);
    assert_eq!(file(claimed[0]), Some("poi/blocks/a.json"));
    assert_eq!(referenced(claimed[0]), Some(("poi type", "test:b")));
}
