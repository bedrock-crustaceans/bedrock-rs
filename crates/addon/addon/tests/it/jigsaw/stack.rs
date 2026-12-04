//! The jigsaw group over a stack of packs: which pack's definition of an identifier is kept,
//! what a document refused at registration does to the packs below it, the metadata file of
//! the top pack, and which files of a pack the stack reads.

use bedrock_addon::diagnostic::{Diagnostic, Severity};
use bedrock_addon::families::jigsaw;
use bedrock_addon::id::{JigsawStructureId, StructureSetId, TemplatePoolId};
use bedrock_addon::pack::{Behavior, PackStack};
use bedrock_addon::storage::PackPath;

use super::common::{document, load_fixture, pack, stack};

/// A structure identifier literal.
fn structure_id(id: &'static str) -> JigsawStructureId {
    JigsawStructureId::from_static(id)
}

#[test]
fn the_top_pack_s_definition_wins() {
    let stack = load_fixture("duplicate_identifiers");
    let ruin = stack
        .jigsaw()
        .structures
        .get(&structure_id("demo:ruin"))
        .expect("kept");
    assert_eq!(ruin.max_depth, 7, "the high-priority pack's");
    assert_eq!(ruin.origin().pack.index(), Some(0));
}

#[test]
fn within_a_pack_the_first_file_wins() {
    let stack = load_fixture("duplicate_identifiers");
    let dup = stack
        .jigsaw()
        .structures
        .get(&structure_id("demo:dup"))
        .expect("kept");
    assert_eq!(dup.max_depth, 1, "the first file of the pack");
}

#[test]
fn a_structure_and_a_pool_may_share_an_identifier() {
    let stack = load_fixture("duplicate_identifiers");
    assert!(
        stack
            .jigsaw()
            .pools
            .contains(&TemplatePoolId::from_static("demo:ruin")),
        "families are separate"
    );
}

#[test]
fn json_below_the_four_folders_and_dat_directly_in_metadata_are_read() {
    let stack = load_fixture("files_of_a_pack");
    let jigsaw = stack.jigsaw();
    let b = jigsaw
        .structures
        .get(&structure_id("demo:b"))
        .expect("loaded");
    assert_eq!(b.origin().path.as_str(), "worldgen/structures/sub/b.json");
}

/// A minimal structure payload with `identifier`.
fn structure(identifier: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "step": "surface_structures", "start_pool": "demo:start", "max_depth": 1, "start_height": {{"type": "constant", "value": {{"absolute": 0}}}}}}"#
    )
}

/// A minimal pool payload with `identifier`.
fn pool(identifier: &str) -> String {
    format!(r#"{{"description": {{"identifier": "{identifier}"}}, "elements": []}}"#)
}

/// A minimal set payload with `identifier`.
fn set(identifier: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "placement": {{"type": "minecraft:random_spread", "salt": 1, "separation": 1, "spacing": 4}}, "structures": []}}"#
    )
}

/// A minimal processor list payload with `identifier`.
fn processors(identifier: &str) -> String {
    format!(r#"{{"description": {{"identifier": "{identifier}"}}, "processors": []}}"#)
}

/// Two definitions of one identifier in one pack and in a lower pack: the first in walk order
/// of the top pack stays, each other one is a `ShadowedDefinition` information. The game drops
/// a later definition silently; the crate says so.
fn duplicate_identifier(directory: &str, key: &str, payload: &str) {
    let file = |name: &str| {
        (
            format!("worldgen/{directory}/{name}.json"),
            document("1.21.20", key, payload).into_bytes(),
        )
    };
    let top = pack(10, vec![file("a"), file("b")]);
    let low = pack(20, vec![file("a")]);
    let stack = stack(vec![top, low]);
    let shadowed: Vec<(Option<usize>, String)> = stack
        .jigsaw()
        .diagnostics()
        .filter(|d| matches!(d.code.id(), "core/shadowed_definition"))
        .map(|d| {
            assert_eq!(d.severity, Severity::Info);
            (
                d.location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon::pack::PackRef::index),
                d.location.path.as_ref().unwrap().as_str().to_owned(),
            )
        })
        .collect();
    assert_eq!(shadowed.len(), 2, "{shadowed:?}");
    assert!(shadowed.contains(&(Some(0), format!("worldgen/{directory}/b.json"))));
    assert!(shadowed.contains(&(Some(1), format!("worldgen/{directory}/a.json"))));
}

#[test]
fn every_later_structure_of_an_identifier_is_shadowed() {
    duplicate_identifier("structures", "minecraft:jigsaw", &structure("demo:a"));
}

#[test]
fn every_later_pool_of_an_identifier_is_shadowed() {
    duplicate_identifier("template_pools", "minecraft:template_pool", &pool("demo:a"));
}

#[test]
fn every_later_set_of_an_identifier_is_shadowed() {
    duplicate_identifier("structure_sets", "minecraft:structure_set", &set("demo:a"));
}

#[test]
fn every_later_processor_list_of_an_identifier_is_shadowed() {
    duplicate_identifier(
        "processors",
        "minecraft:processor_list",
        &processors("demo:a"),
    );
}

#[test]
fn the_top_pack_s_metadata_file_wins() {
    let dat = |version: &str| {
        let mut bytes = vec![u8::try_from(version.len()).unwrap()];
        bytes.extend_from_slice(version.as_bytes());
        bytes
    };
    let top = pack(
        10,
        vec![("worldgen/metadata/m.dat".to_owned(), dat("1.21.90"))],
    );
    let low = pack(
        20,
        vec![("worldgen/metadata/m.dat".to_owned(), dat("1.21.50"))],
    );
    let stack = stack(vec![top, low]);
    let file = stack
        .jigsaw()
        .metadata
        .get(&PackPath::new("worldgen/metadata/m.dat").unwrap())
        .expect("the file");
    assert_eq!(file.format_version, "1.21.90");
}

/// A structure set with `separation` and `spacing`.
fn spaced_set(separation: u16, spacing: u16) -> String {
    format!(
        r#"{{"description": {{"identifier": "minecraft:trail_ruins"}}, "placement": {{"type": "minecraft:random_spread", "salt": 1, "separation": {separation}, "spacing": {spacing}}}, "structures": [{{"structure": "minecraft:trail_ruins", "weight": 1}}]}}"#
    )
}

/// A stack of structure-set files at one path, top first: `(separation, spacing)` of each,
/// `None` for a file whose payload does not parse.
fn set_stack(sets: &[Option<(u16, u16)>]) -> PackStack<Behavior> {
    let packs = sets
        .iter()
        .enumerate()
        .map(|(i, set)| {
            let payload = match set {
                Some((separation, spacing)) => spaced_set(*separation, *spacing),
                None => r#"{"description": {"identifier": "minecraft:trail_ruins"}}"#.to_owned(),
            };
            let text = document("1.21.20", "minecraft:structure_set", &payload);
            pack(
                10 * (u128::try_from(i).unwrap() + 1),
                vec![(
                    "worldgen/structure_sets/s.json".to_owned(),
                    text.into_bytes(),
                )],
            )
        })
        .collect();
    stack(packs)
}

/// The pack index and spacing of the effective `minecraft:trail_ruins` set.
fn effective_set(stack: &PackStack<Behavior>) -> Option<(Option<usize>, u16)> {
    let id = bedrock_addon::id::Id::parse("minecraft:trail_ruins");
    let set = stack.jigsaw().structure_sets.get(&id)?;
    Some((set.origin().pack.index(), set.placement.spacing))
}

/// The pack indexes of the findings named `code` at `severity`.
fn packs_of(stack: &PackStack<Behavior>, code: &str, severity: Severity) -> Vec<Option<usize>> {
    stack
        .jigsaw()
        .diagnostics()
        .filter(|d| d.code.id() == code && d.severity == severity)
        .map(|d| {
            d.location
                .pack
                .as_ref()
                .and_then(bedrock_addon::pack::PackRef::index)
        })
        .collect()
}

// The game compares the new document's `description.identifier` byte for byte with every
// document already in the list and drops a match silently; the registration checks run
// after all packs are loaded, and a set that fails them is not
// recorded. So the top pack's set holds the identifier when it fails the spacing check: the lower pack's
// set was dropped before the check ran.
#[test]
fn a_set_refused_at_registration_keeps_the_lower_pack_s_set_out() {
    let stack = set_stack(&[Some((4, 8)), Some((4, 9))]);
    assert_eq!(effective_set(&stack), None);
    assert_eq!(
        packs_of(&stack, "jigsaw/spacing_separation", Severity::Error),
        [Some(0)],
        "the spacing check is reported on the top pack's set"
    );
    assert_eq!(
        packs_of(&stack, "core/shadowed_definition", Severity::Info),
        [Some(1)],
        "the lower set is reported as shadowed (ours; vanilla drops it silently)"
    );
}

#[test]
fn a_set_refused_at_registration_keeps_every_lower_set_out() {
    let stack = set_stack(&[Some((4, 8)), Some((4, 10)), Some((4, 12))]);
    assert_eq!(effective_set(&stack), None);
    assert_eq!(
        packs_of(&stack, "jigsaw/spacing_separation", Severity::Error),
        [Some(0)]
    );
    assert_eq!(
        packs_of(&stack, "core/shadowed_definition", Severity::Info),
        [Some(1), Some(2)]
    );
}

#[test]
fn a_set_refused_at_registration_in_the_middle_leaves_the_top_pack_s_set_effective() {
    let stack = set_stack(&[Some((4, 9)), Some((4, 8)), Some((4, 12))]);
    assert_eq!(effective_set(&stack), Some((Some(0), 9)));
}

// A file that fails to parse is "skipped": its document never reaches the
// vector, so the next pack's document of that identifier is appended and registered.
#[test]
fn a_set_that_fails_to_parse_leaves_the_next_pack_s_set_effective() {
    let stack = set_stack(&[None, Some((4, 9))]);
    assert_eq!(effective_set(&stack), Some((Some(1), 9)));
    let stack = set_stack(&[None, Some((4, 10)), Some((4, 12))]);
    assert_eq!(effective_set(&stack), Some((Some(1), 10)));
}

// Below a set refused at registration, a file that does not parse is still skipped, and the
// set below it is still kept out.
#[test]
fn a_set_that_fails_to_parse_below_a_refused_set_leaves_the_lower_set_out() {
    let stack = set_stack(&[Some((4, 8)), None, Some((4, 12))]);
    assert_eq!(effective_set(&stack), None);
}

/// A valid set payload of `id`, spacing `spacing`.
fn registered_set(id: &str, spacing: u16) -> String {
    document(
        "1.21.20",
        "minecraft:structure_set",
        &format!(
            r#"{{"description": {{"identifier": "{id}"}}, "placement": {{"type": "minecraft:random_spread", "salt": 1, "separation": 4, "spacing": {spacing}}}, "structures": [{{"structure": "demo:a", "weight": 1}}]}}"#
        ),
    )
}

/// A stack of `packs`, top first, each a list of (file name, identifier, spacing).
fn stack_of(packs: &[&[(&str, &str, u16)]]) -> PackStack<Behavior> {
    let packs = packs
        .iter()
        .enumerate()
        .map(|(i, sets)| {
            let files = sets
                .iter()
                .map(|(path, id, spacing)| {
                    (
                        format!("worldgen/structure_sets/{path}.json"),
                        registered_set(id, *spacing).into_bytes(),
                    )
                })
                .collect();
            pack(10 * (u128::try_from(i).unwrap() + 1), files)
        })
        .collect();
    stack(packs)
}

/// The findings that the game's record of a set was refused.
fn already_registered(stack: &PackStack<Behavior>) -> Vec<Diagnostic> {
    stack
        .jigsaw()
        .structure_sets
        .diagnostics()
        .filter(|f| f.code.is(&jigsaw::codes::SET_ALREADY_REGISTERED))
        .cloned()
        .collect()
}

#[test]
fn sets_of_one_identifier_in_two_packs_are_no_collision() {
    // Across two packs: the game's map of structure sets keeps the first.
    let stack = stack_of(&[
        &[("a", "demo:ruins", 12)][..],
        &[("a", "demo:ruins", 20)][..],
    ]);
    assert!(already_registered(&stack).is_empty());
    let ruins = stack
        .jigsaw()
        .structure_sets
        .get(&StructureSetId::parse("demo:ruins"))
        .map(|set| set.placement.spacing);
    assert_eq!(ruins, Some(12));
}
