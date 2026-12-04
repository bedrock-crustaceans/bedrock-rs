//! The fogs of a resource stack (`rp.fogs()`): which pack's and which file's definition wins,
//! what a shadowed or failed definition leaves, and which files a stack load reads.

use bedrock_addon::diagnostic::{Diagnostic, Kind, Severity};
use bedrock_addon::document::Registry;
use bedrock_addon::families::fog::FogSettings;
use bedrock_addon::id::FogId;
use bedrock_addon::pack::PackRef;

use super::common::{doc, line, named};
use super::stacks::{stacks, stacks_with};

fn id(name: &str) -> FogId {
    FogId::parse(name)
}

fn found<'r>(
    registry: &'r Registry<FogSettings>,
    name: &str,
    severity: Severity,
) -> Vec<&'r Diagnostic> {
    registry
        .diagnostics()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .collect()
}

/// Whether `id` is a code of a shadowed definition, whatever the family that words it.
fn is_shadowed_definition(id: &str) -> bool {
    matches!(
        id,
        "core/shadowed_definition"
            | "core/shadowed_definition_worded"
            | "dimension/replaced_registration"
            | "item/overridden_by_a_higher_pack"
            | "material/variant_replaced"
    )
}

fn all(registry: &Registry<FogSettings>) -> Vec<String> {
    registry.diagnostics().map(line).collect()
}

#[test]
fn identifiers_that_differ_in_case_are_two_definitions() {
    let upper = named("1.21.90", "Demo:Fog", "");
    let lower = named("1.21.90", "demo:fog", "");
    let set = stacks(&[&[("fogs/a.json", &upper)], &[("fogs/a.json", &lower)]]);
    let registry = set.resource.fogs();
    assert_eq!(registry.len(), 2, "{:?}", all(registry));
    assert_eq!(
        registry.get(&id("Demo:Fog")).unwrap().origin().pack.index(),
        Some(0)
    );
    assert_eq!(
        registry.get(&id("demo:fog")).unwrap().origin().pack.index(),
        Some(1)
    );
    assert!(
        registry
            .diagnostics()
            .all(|f| !(is_shadowed_definition(f.code.id()) && f.severity == Severity::Info))
    );
}

/// A pack of `doc("1.26.20")` with an air distance over a pack of `doc("1.21.90")`, one file
/// each.
fn two_packs_of_one_fog() -> bedrock_addon::pack::StackSet {
    let top = doc("1.26.20", r#""distance": {"air": {"fog_end": 1}}"#);
    let bottom = doc("1.21.90", "");
    stacks(&[&[("fogs/a.json", &top)], &[("fogs/b.json", &bottom)]])
}

#[test]
fn the_top_pack_s_definition_wins() {
    let set = two_packs_of_one_fog();
    let registry = set.resource.fogs();
    assert_eq!(registry.len(), 1);
    let fog = registry.get(&id("demo:fog")).unwrap();
    assert_eq!(fog.origin().pack.index(), Some(0));
    assert!(fog.distance.is_some());
}

/// The game skips the lower pack's definition in silence; we note it with an information at
/// that pack.
#[test]
fn a_shadowed_definition_is_noted_with_an_info_at_the_lower_pack() {
    let set = two_packs_of_one_fog();
    let registry = set.resource.fogs();
    let shadowed = found(registry, "core/shadowed_definition", Severity::Info);
    assert_eq!(shadowed.len(), 1, "{:?}", all(registry));
    assert_eq!(
        shadowed[0].location.pack.as_ref().and_then(PackRef::index),
        Some(1)
    );
}

/// A pack whose `fogs/a.json` is below the floor over a pack whose `fogs/a.json` loads.
fn a_failed_top_over_a_good_bottom() -> bedrock_addon::pack::StackSet {
    let top = doc("1.16.0", "");
    let bottom = doc("1.21.90", "");
    stacks(&[&[("fogs/a.json", &top)], &[("fogs/a.json", &bottom)]])
}

#[test]
fn a_definition_that_fails_in_the_top_pack_falls_through_to_the_lower_one() {
    let set = a_failed_top_over_a_good_bottom();
    let registry = set.resource.fogs();
    let fog = registry.get(&id("demo:fog")).unwrap();
    assert_eq!(fog.origin().pack.index(), Some(1));
    assert_eq!(
        found(registry, "fog/unsupported_version", Severity::Error).len(),
        1
    );
    assert_eq!(registry.rejected().len(), 1);
}

#[test]
fn a_definition_that_fails_shadows_nothing() {
    let set = a_failed_top_over_a_good_bottom();
    let registry = set.resource.fogs();
    assert!(
        registry
            .diagnostics()
            .all(|f| !(is_shadowed_definition(f.code.id()) && f.severity == Severity::Info))
    );
}

#[test]
fn an_empty_file_of_a_pack_is_reported_at_its_path_and_the_others_load() {
    let good = doc("1.26.20", "");
    let set = stacks(&[&[("fogs/a.json", ""), ("fogs/b.json", &good)]]);
    let registry = set.resource.fogs();
    let empty = found(registry, "fog/empty_resource", Severity::Error);
    assert_eq!(empty.len(), 1, "{:?}", all(registry));
    assert_eq!(
        empty[0].code.to_string(),
        "The raw Json in was empty after getting resources."
    );
    assert_eq!(
        empty[0].location.path.as_ref().unwrap().as_str(),
        "fogs/a.json"
    );
    assert_eq!(registry.len(), 1);
}

#[test]
fn only_json_files_directly_in_fogs_are_read() {
    let good = doc("1.26.20", "");
    let other = named("1.26.20", "demo:other", "");
    let set = stacks(&[&[
        ("fogs/a.json", good.as_str()),
        ("fogs/sub/b.json", other.as_str()),
        ("fogs/c.JSON", other.as_str()),
        ("fogs/d.txt", other.as_str()),
    ]]);
    let registry = set.resource.fogs();
    assert_eq!(registry.len(), 1, "{:?}", all(registry));
    assert!(registry.get(&id("demo:fog")).is_some());
    assert!(all(registry).is_empty());
}

/// The registry answers by the identifier as written, with no link pass.
#[test]
fn the_registry_finds_a_fog_by_its_identifier_as_written() {
    let fog = doc("1.26.20", "");
    let set = stacks(&[&[("fogs/a.json", fog.as_str())]]);
    let registry = set.resource.fogs();
    assert!(registry.get(&id("demo:fog")).is_some());
    assert!(registry.get(&id("demo:missing")).is_none());
    assert!(registry.get(&id("Demo:Fog")).is_none());
}

/// Two files of one pack defining one fog, `first` with an air distance and `later` with an
/// unknown member, in either order of the list.
fn one_pack_of_two_files() -> [bedrock_addon::pack::StackSet; 2] {
    let first = doc("1.26.20", r#""distance": {"air": {"fog_end": 1}}"#);
    let later = doc("1.26.20", r#""unknown": 1"#);
    [
        stacks(&[&[
            ("fogs/a.json", first.as_str()),
            ("fogs/b.json", later.as_str()),
        ]]),
        stacks(&[&[
            ("fogs/b.json", later.as_str()),
            ("fogs/a.json", first.as_str()),
        ]]),
    ]
}

/// Inside one pack the first file to register an identifier keeps it, as across packs. Files of
/// a pack are read in path order (the game's order inside a pack is not specified).
#[test]
fn inside_one_pack_the_first_file_in_path_order_wins() {
    for set in one_pack_of_two_files() {
        let registry = set.resource.fogs();
        assert_eq!(registry.len(), 1);
        let fog = registry.get(&id("demo:fog")).unwrap();
        assert_eq!(fog.origin().path.as_str(), "fogs/a.json");
        assert!(fog.distance.is_some());
        assert!(registry.rejected().is_empty());
    }
}

/// The later file of the pack is skipped with the shadowed-definition information (ours), not
/// as a duplicate.
#[test]
fn the_later_file_of_one_pack_is_noted_as_shadowed() {
    for set in one_pack_of_two_files() {
        let registry = set.resource.fogs();
        let shadowed = found(registry, "core/shadowed_definition", Severity::Info);
        assert_eq!(shadowed.len(), 1, "{:?}", all(registry));
        assert_eq!(
            shadowed[0].location.path.as_ref().unwrap().as_str(),
            "fogs/b.json"
        );
        assert!(
            registry.diagnostics().all(|f| f.kind() != Kind::Duplicate),
            "{:?}",
            all(registry)
        );
    }
}

/// The game parsed the later file before it skipped it: its findings stay.
#[test]
fn a_shadowed_file_keeps_the_findings_of_its_parse() {
    for set in one_pack_of_two_files() {
        let registry = set.resource.fogs();
        let unknown = found(registry, "core/unrecognized_field", Severity::Info);
        assert_eq!(unknown.len(), 1, "{:?}", all(registry));
        assert_eq!(
            unknown[0].location.path.as_ref().unwrap().as_str(),
            "fogs/b.json"
        );
    }
}

#[test]
fn every_shadowed_file_of_one_pack_and_of_a_lower_pack_is_noted() {
    let fog = doc("1.26.20", "");
    let set = stacks(&[
        &[
            ("fogs/a.json", fog.as_str()),
            ("fogs/b.json", fog.as_str()),
            ("fogs/c.json", fog.as_str()),
        ],
        &[("fogs/a.json", fog.as_str())],
    ]);
    let registry = set.resource.fogs();
    let winner = registry.get(&id("demo:fog")).unwrap();
    assert_eq!(winner.origin().pack.index(), Some(0));
    assert_eq!(winner.origin().path.as_str(), "fogs/a.json");
    let mut shadowed: Vec<(Option<usize>, String)> =
        found(registry, "core/shadowed_definition", Severity::Info)
            .iter()
            .map(|f| {
                (
                    f.location.pack.as_ref().and_then(PackRef::index),
                    f.location.path.as_ref().unwrap().as_str().to_owned(),
                )
            })
            .collect();
    shadowed.sort();
    assert_eq!(
        shadowed,
        [
            (Some(0), "fogs/b.json".to_owned()),
            (Some(0), "fogs/c.json".to_owned()),
            (Some(1), "fogs/a.json".to_owned()),
        ]
    );
}

/// A lower pack's definition is the registry's to shadow, and so is a later file of the same
/// pack: both stay in the identifier's layers, behind the effective one, in walk order.
#[test]
fn a_lower_pack_s_definition_and_a_later_file_stay_layers() {
    let fog = doc("1.26.20", "");
    let set = stacks_with(
        &[
            &[("fogs/a.json", fog.as_str()), ("fogs/b.json", fog.as_str())],
            &[("fogs/a.json", fog.as_str())],
        ],
        true,
    );
    let registry = set.resource.fogs();
    let layers: Vec<(Option<usize>, String)> = registry
        .layers(&id("demo:fog"))
        .map(|document| {
            (
                document.origin().pack.index(),
                document.origin().path.as_str().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        layers,
        [
            (Some(0), "fogs/a.json".to_owned()),
            (Some(0), "fogs/b.json".to_owned()),
            (Some(1), "fogs/a.json".to_owned())
        ]
    );
}
