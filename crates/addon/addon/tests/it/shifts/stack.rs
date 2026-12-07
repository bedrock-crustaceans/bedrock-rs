//! The stack: the accessor and the registry across packs.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::shifts::codes::{FAILED_TO_LOAD, OVERRIDDEN};
use bedrock_addon::id::ShiftCollectionName;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, OpenOptions, Pack, PackOrigin, PackStack};
use bedrock_addon::storage::PackPath;
use uuid::Uuid;

const PATH: &str = "shifts.json";

/// A 1.26.20 document around `collections` (the array's elements).
fn file(collections: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:shifts": {{"collections": [{collections}]}}}}"#
    )
}

/// One entry, as the game's loader tests write it.
fn entry(collection: &str, steps: &[&str]) -> String {
    let steps: Vec<String> = steps.iter().map(|step| format!("\"{step}\"")).collect();
    format!(
        r#"{{ "collection": "{collection}", "steps": [{}] }}"#,
        steps.join(", ")
    )
}

fn manifest(uuid: u128) -> String {
    format!(
        r#"{{"format_version": 2, "header": {{"name": "pack {uuid}", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 26, 40]}}, "modules": [{{"type": "data", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
        Uuid::from_u128(uuid),
        Uuid::from_u128(uuid + 1000),
    )
}

fn pack_from(uuid: u128, origin: PackOrigin, files: &[(&str, &str)]) -> Pack {
    let mut all = vec![(
        PackPath::new("manifest.json").unwrap(),
        manifest(uuid).into_bytes(),
    )];
    all.extend(
        files
            .iter()
            .map(|(path, text)| (PackPath::new(path).unwrap(), text.as_bytes().to_vec())),
    );
    let options = OpenOptions {
        origin,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).expect("the pack opens")
}

/// A user pack with `shifts.json` of `text`.
fn pack(uuid: u128, text: &str) -> Pack {
    pack_from(uuid, PackOrigin::User, &[(PATH, text)])
}

/// A behaviour stack of `packs`, top first.
fn stack(packs: Vec<Pack>) -> PackStack<Behavior> {
    PackStack::<Behavior>::of(packs, LoadOptions::default()).expect("a behaviour stack")
}

fn seasons() -> ShiftCollectionName {
    ShiftCollectionName::parse("mypack:seasons")
}

fn steps_of<'a>(
    stack: &'a PackStack<Behavior>,
    name: &ShiftCollectionName,
) -> Option<&'a [String]> {
    stack
        .shifts()
        .get(name)
        .map(|document| document.steps.as_slice())
}

const FOUR: [&str; 4] = ["summer", "fall", "winter", "spring"];

/// The game's `SingleCollection` and `MultipleCollections`.
#[test]
fn the_collections_of_a_pack_register_in_order() {
    let text = file(&format!(
        "{}, {}",
        entry("mypack:seasons", &FOUR),
        entry("mypack:school", &["freshman", "sophomore"])
    ));
    let stack = stack(vec![pack(10, &text)]);
    assert_eq!(stack.shifts().len(), 2);
    assert_eq!(steps_of(&stack, &seasons()).unwrap(), FOUR);
    assert_eq!(stack.shifts().diagnostics().count(), 0);
}

/// The game's `TwoPacksSameCollectionId_Load_HigherPriorityWins`: the higher pack's steps
/// replace the lower pack's whole, and the game says so.
#[test]
fn the_higher_pack_replaces_a_collection_whole_and_the_game_says_so() {
    let low = pack(20, &file(&entry("mypack:seasons", &["alpha", "beta"])));
    let high = pack(10, &file(&entry("mypack:seasons", &FOUR)));
    let stack = stack(vec![high, low]);
    assert_eq!(stack.shifts().len(), 1);
    assert_eq!(steps_of(&stack, &seasons()).unwrap(), FOUR);
    assert_eq!(
        stack
            .shifts()
            .get(&seasons())
            .unwrap()
            .origin()
            .pack
            .index(),
        Some(0)
    );
    let notices: Vec<_> = stack
        .shifts()
        .diagnostics()
        .filter(|d| d.code.id() == "shifts/overridden")
        .collect();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].severity, Severity::Info);
    assert_eq!(
        notices[0].code.args_of(&OVERRIDDEN),
        Some(&["mypack:seasons".to_owned()][..])
    );
    // The notice is told at the replaced collection's pack.
    assert_eq!(
        notices[0]
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("pack 20")
    );
}

/// The game's `TwoPacksUniqueCollections`.
#[test]
fn collections_of_different_names_in_two_packs_both_stand() {
    let base = pack(20, &file(&entry("basepack:school", &["a", "b"])));
    let addon = pack(10, &file(&entry("mypack:seasons", &FOUR)));
    let stack = stack(vec![addon, base]);
    assert_eq!(stack.shifts().len(), 2);
    assert!(steps_of(&stack, &ShiftCollectionName::parse("basepack:school")).is_some());
    assert!(steps_of(&stack, &seasons()).is_some());
    assert_eq!(stack.shifts().diagnostics().count(), 0);
}

/// The registry's `RegisterCollection_DuplicateId_OverwritesExisting` through one file: the
/// later entry replaces the earlier.
#[test]
fn a_name_listed_twice_in_one_file_keeps_the_later_entry() {
    let text = file(&format!(
        "{}, {}",
        entry("a:x", &["1", "2"]),
        entry("a:x", &["3"])
    ));
    let stack = stack(vec![pack(10, &text)]);
    let name = ShiftCollectionName::parse("a:x");
    assert_eq!(stack.shifts().len(), 1);
    assert_eq!(steps_of(&stack, &name).unwrap(), ["3"]);
    let notices = stack
        .shifts()
        .diagnostics()
        .filter(|d| d.code.id() == "shifts/overridden")
        .count();
    assert_eq!(notices, 1);
}

/// Collection names are compared byte for byte, as the game's registry compares them.
#[test]
fn collection_names_differing_in_case_are_two_collections() {
    let text = file(&format!(
        "{}, {}",
        entry("mypack:Seasons", &["1"]),
        entry("mypack:seasons", &["2"])
    ));
    let stack = stack(vec![pack(10, &text)]);
    assert_eq!(stack.shifts().len(), 2);
    assert_eq!(stack.shifts().diagnostics().count(), 0);
}

/// The game's `MalformedJson`: a file that fails registers nothing and the pack's name and
/// version are told; the other packs are unaffected.
#[test]
fn a_refused_file_registers_nothing_and_the_lower_pack_stands() {
    let low = pack(20, &file(&entry("a:x", &["1"])));
    let high = pack(
        10,
        r#"{"format_version": "1.26.20", "minecraft:shifts": {"collections": "not_an_array"}}"#,
    );
    let stack = stack(vec![high, low]);
    let registry = stack.shifts();
    assert_eq!(
        steps_of(&stack, &ShiftCollectionName::parse("a:x")).unwrap(),
        ["1"]
    );
    assert_eq!(registry.rejected().len(), 1);
    let closing: Vec<_> = registry
        .diagnostics()
        .filter(|d| d.code.id() == "shifts/failed_to_load")
        .collect();
    assert_eq!(closing.len(), 1);
    assert_eq!(closing[0].severity, Severity::Error);
    // The game names the pack by its name and version, `<name>_<version>`.
    assert_eq!(
        closing[0].code.args_of(&FAILED_TO_LOAD),
        Some(&["pack 10_1.0.0".to_owned()][..])
    );
}

/// The game's `NonBaseGamePackMinecraftNamespace`: the whole file is dropped, the valid
/// collection beside the refused one included.
#[test]
fn a_user_pack_declaring_minecraft_loses_its_whole_file() {
    let text = file(&format!(
        "{}, {}",
        entry("mypack:seasons", &FOUR),
        entry("minecraft:seasons", &["a", "b"])
    ));
    let stack = stack(vec![pack(10, &text)]);
    assert!(stack.shifts().is_empty());
    let codes: Vec<&str> = stack.shifts().diagnostics().map(|d| d.code.id()).collect();
    assert!(codes.contains(&"shifts/invalid_namespace"), "{codes:?}");
    assert!(codes.contains(&"shifts/failed_to_load"), "{codes:?}");
}

/// The game's `BaseGamePackMinecraftNamespace`.
#[test]
fn a_base_game_pack_may_declare_minecraft() {
    let base = pack_from(
        10,
        PackOrigin::Package,
        &[(PATH, &file(&entry("minecraft:seasons", &["a", "b"])))],
    );
    let stack = stack(vec![base]);
    let name = ShiftCollectionName::parse("minecraft:seasons");
    assert_eq!(steps_of(&stack, &name).unwrap(), ["a", "b"]);
    assert_eq!(stack.shifts().diagnostics().count(), 0);
}

/// The game's `PackWithNoShiftsFile`; and the one root path is the only one it asks a pack for.
#[test]
fn only_the_root_file_is_read() {
    let text = file(&entry("mypack:seasons", &FOUR));
    let stack = stack(vec![pack_from(
        10,
        PackOrigin::User,
        &[
            ("unrelated.json", r#"{"some": "data"}"#),
            ("shifts/shifts.json", &text),
            ("shifts.json.bak", &text),
        ],
    )]);
    assert!(stack.shifts().is_empty());
    assert_eq!(stack.shifts().diagnostics().count(), 0);
    assert!(stack.shifts().rejected().is_empty());
}
