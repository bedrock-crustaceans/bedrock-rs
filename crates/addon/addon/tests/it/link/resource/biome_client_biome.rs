//! The biome a client biome is for, what the claim of a document the link pass refuses costs
//! the packs below it, and the water surface `biomes_client.json` puts over a client biome's.

use bedrock_addon::diagnostic::{DiagnosticDetail, Diagnostics, Phase, ReferenceHint, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, StackSet};

use super::common::{Told, told};
use crate::link::common::{hosted, link, link_with, resource_pack, stacks_of};

pub(super) const FILE: &str = "biomes/glade.client_biome.json";
pub(super) const IDENTIFIER: &str = "minecraft:client_biome/description/identifier";

/// A client biome of `version` for `identifier` with `components` (a JSON object's members).
pub(super) fn client(version: &str, identifier: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:client_biome": {{
            "description": {{"identifier": "{identifier}"}}, "components": {{{components}}}}}}}"#
    )
}

/// A client biome of the newest format for a biome of the game.
pub(super) fn plains(components: &str) -> String {
    client("1.21.130", "minecraft:plains", components)
}

/// A behaviour-pack biome `identifier`.
pub(super) fn biome(identifier: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.30", "minecraft:biome": {{"description": {{"identifier": "{identifier}"}},
            "components": {{"minecraft:climate": {{"temperature": 0.5}}}}}}}}"#
    )
}

/// A fog definition `identifier`.
#[cfg(feature = "fog")]
pub(super) fn fog(identifier: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:fog_settings": {{"description": {{"identifier": "{identifier}"}}}}}}"#
    )
}

/// The findings of the rules of this file: every finding of a client-biome file or of
/// `biomes_client.json`.
pub(super) fn of_biomes(found: &Diagnostics) -> Vec<Told> {
    // The client's own findings: the game's validator line beside each is
    // `linked_asset.rs`'s.
    found
        .iter()
        .filter(|finding| !crate::link::common::is_second_validator_line(finding, found))
        .filter(|finding| {
            finding.location.path.as_ref().is_some_and(|path| {
                path.as_str().starts_with("biomes/") || path.as_str() == "biomes_client.json"
            })
        })
        .map(told)
        .collect()
}

/// The texts of the findings [`of_biomes`] selects.
#[cfg(all(feature = "fog", feature = "deferred_settings"))]
pub(super) fn texts(found: &Diagnostics) -> Vec<String> {
    found
        .iter()
        .filter(|finding| !crate::link::common::is_second_validator_line(finding, found))
        .filter(|finding| {
            finding.location.path.as_ref().is_some_and(|path| {
                path.as_str().starts_with("biomes/") || path.as_str() == "biomes_client.json"
            })
        })
        .map(|finding| finding.code.to_string())
        .collect()
}

/// A world of the resource packs `packs` (top first, `rp 2`, `rp 3`, …), linked.
pub(super) fn linked(packs: &[&[(&'static str, &str)]]) -> Diagnostics {
    world(packs).link()
}

/// The stacks of [`linked`].
pub(super) fn world(packs: &[&[(&'static str, &str)]]) -> StackSet {
    let packs = packs
        .iter()
        .zip(2..)
        .map(|(files, n)| resource_pack(n, files))
        .collect();
    stacks_of(Vec::new(), packs, LoadOptions::default())
}

// ---- the biome ----------------------------------------------------------------------------

#[test]
fn a_biome_client_of_a_biome_a_behaviour_pack_defines_is_no_finding() {
    let found = link(
        &[("biomes/moor.json", &biome("demo:moor"))],
        &[(FILE, &client("1.21.130", "demo:moor", ""))],
    );
    assert_eq!(of_biomes(&found), []);
}

#[test]
fn a_biome_client_of_a_biome_of_the_game_is_no_finding() {
    // Without a host the crate's own list of the game's biomes answers.
    assert_eq!(of_biomes(&link(&[], &[(FILE, &plains(""))])), []);
    // With a host, the host does: yes for a biome only it knows, no for one it does not list.
    let host = || hosted(&[("biome", "demo:hosted")]);
    let options = LinkOptions::default();
    let found = link_with(
        &[],
        &[(FILE, &client("1.21.130", "demo:hosted", ""))],
        host(),
        options,
    );
    assert_eq!(of_biomes(&found), []);
    let found = link_with(&[], &[(FILE, &plains(""))], host(), options);
    assert_eq!(
        of_biomes(&found)
            .iter()
            .map(|told| told.7.as_str())
            .collect::<Vec<_>>(),
        ["minecraft:plains"]
    );
}

#[test]
fn a_biome_client_of_no_biome_is_an_error_with_the_clients_text() {
    let found = link(&[], &[(FILE, &client("1.21.130", "demo:nowhere", ""))]);
    assert_eq!(
        of_biomes(&found),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            Phase::Link,
            "rp 2".to_owned(),
            FILE.to_owned(),
            IDENTIFIER.to_owned(),
            "biome",
            "demo:nowhere".to_owned()
        )]
    );
    let finding = found
        .iter()
        .find(|finding| finding.code.id() == "core/unresolved_reference_worded")
        .expect("the finding");
    assert_eq!(
        finding.code.to_string(),
        "Loaded client biome but no biome with that name exists: demo:nowhere"
    );
}

#[test]
fn an_older_documents_bare_name_is_a_minecraft_biome() {
    // Both sides of the upgrade's `minecraft:` prefix: `plains` is the game's biome, and
    // `nowhere` is `minecraft:nowhere`, which nothing is.
    let found = link(&[], &[(FILE, &client("1.21.40", "plains", ""))]);
    assert_eq!(of_biomes(&found), []);
    let found = link(&[], &[(FILE, &client("1.21.40", "nowhere", ""))]);
    assert_eq!(
        of_biomes(&found)
            .iter()
            .map(|told| (told.0, told.1, told.5.as_str(), told.7.as_str()))
            .collect::<Vec<_>>(),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            IDENTIFIER,
            "minecraft:nowhere"
        )]
    );
}

// the component checks of the load and the lookup of the link pass stand side by side.
#[test]
fn a_claim_the_component_checks_refused_is_still_asked_for_its_biome() {
    let opaque = r#""minecraft:water_appearance": {"surface_opacity": 2.0}"#;
    let set = world(&[&[(FILE, &client("1.21.130", "demo:nowhere", opaque))]]);
    // The load refused the document and keeps no document of it.
    let registry = set.resource.biomes_client();
    assert_eq!((registry.len(), registry.rejected().len()), (0, 1));
    assert_eq!(
        of_biomes(&set.link()),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            Phase::Link,
            "rp 2".to_owned(),
            FILE.to_owned(),
            IDENTIFIER.to_owned(),
            "biome",
            "demo:nowhere".to_owned()
        )]
    );
    // The same document for a biome of the game: the load's error is all there is.
    let set = world(&[&[(FILE, &plains(opaque))]]);
    assert_eq!(set.resource.biomes_client().rejected().len(), 1);
    assert_eq!(of_biomes(&set.link()), []);
    // A file that does not load at all claims nothing and names no biome.
    let set = world(&[&[(FILE, "{ not json")]]);
    assert_eq!(set.resource.biomes_client().rejected().len(), 1);
    assert_eq!(of_biomes(&set.link()), []);
}

/// A refused document claims its biome only where the client looks at it: below a
/// higher pack's document for the same biome it is shadowed, refused or not, and the unknown
/// biome is told once, at the claim.
#[test]
fn a_refused_document_a_higher_pack_shadows_is_not_asked_again() {
    let opaque = r#""minecraft:water_appearance": {"surface_opacity": 2.0}"#;
    let valid = client("1.21.130", "demo:nowhere", "");
    let refused = client("1.21.130", "demo:nowhere", opaque);
    let unknown = |set: &bedrock_addon::pack::StackSet| -> Vec<Told> {
        of_biomes(&set.link())
            .into_iter()
            .filter(|told| told.0 == "core/unresolved_reference_worded")
            .collect()
    };
    let at = |pack: &str, file: &str| {
        (
            "core/unresolved_reference_worded",
            Severity::Error,
            Phase::Link,
            pack.to_owned(),
            file.to_owned(),
            IDENTIFIER.to_owned(),
            "biome",
            "demo:nowhere".to_owned(),
        )
    };
    // A valid claim above a refused document.
    let set = world(&[&[(FILE, &valid)], &[("biomes/low.json", &refused)]]);
    assert_eq!(unknown(&set), [at("rp 2", FILE)]);
    // Two refused documents: the higher one claims.
    let set = world(&[&[(FILE, &refused)], &[("biomes/low.json", &refused)]]);
    eprintln!(
        "rejected: {}",
        set.resource.biomes_client().rejected().len()
    );
    assert_eq!(unknown(&set), [at("rp 2", FILE)]);
    // A refused document above a valid one still claims (the valid one is shadowed).
    let set = world(&[&[(FILE, &refused)], &[("biomes/low.json", &valid)]]);
    assert_eq!(unknown(&set), [at("rp 2", FILE)]);
}

// ---- the claim of a refused document ---------------------------------------------------------

/// The `BiomeClientShadowsLowerPacks` findings: `(pack, file, JSON path, severity, detail)`.
pub(super) fn shadows(found: &Diagnostics) -> Vec<(String, String, String, Severity, String)> {
    found
        .iter()
        .filter(|finding| finding.code.id() == "core/biome_client_shadows_lower_packs")
        .map(|finding| {
            let told = told(finding);
            let detail = finding.detail.as_ref().map_or_default(ToString::to_string);
            assert_eq!(finding.phase, Phase::Link);
            (told.3, told.4, told.5, told.1, detail)
        })
        .collect()
}

#[test]
fn a_refused_claim_is_told_once_for_each_pack_it_shadows() {
    let top = client("1.21.130", "demo:nowhere", "");
    let lower = client(
        "1.21.130",
        "demo:nowhere",
        r##""minecraft:sky_color": {"sky_color": "#222222"}"##,
    );
    let other = client("1.21.130", "demo:elsewhere", "");
    let found = linked(&[
        &[(FILE, &top)],
        &[("biomes/a.json", &lower), ("biomes/other.json", &other)],
        &[("biomes/b.json", &lower)],
    ]);
    let shadow = |pack: &str| {
        (
            "rp 2".to_owned(),
            FILE.to_owned(),
            IDENTIFIER.to_owned(),
            Severity::Info,
            format!(": pack '{pack}' (shadowed by a higher-priority definition)"),
        )
    };
    assert_eq!(shadows(&found), [shadow("rp 3"), shadow("rp 4")]);
    // The detail is a reference to the pack, by its name.
    let finding = found
        .iter()
        .find(|finding| finding.code.id() == "core/biome_client_shadows_lower_packs")
        .expect("the warning");
    assert!(
        matches!(
            finding.detail.as_deref(),
            Some(DiagnosticDetail::Reference { kind: "pack", id, hint: Some(ReferenceHint::Shadowed) })
                if id == "rp 3"
        ),
        "{finding:?}"
    );
    // The registry is as the load left it: the refused claim is still its document.
    let set = world(&[&[(FILE, &top)], &[("biomes/a.json", &lower)]]);
    let _ = set.link();
    let id = bedrock_addon::id::BiomeId::parse("demo:nowhere");
    let kept = set.resource.biomes_client().get(&id).expect("the claim");
    assert_eq!(kept.origin().pack.name(), "rp 2");
}

#[test]
fn a_refused_claim_that_shadows_nothing_tells_no_shadowing() {
    // Alone, and above a pack whose document is for another biome.
    let top = client("1.21.130", "demo:nowhere", "");
    let other = client("1.21.130", "demo:elsewhere", "");
    assert_eq!(shadows(&linked(&[&[(FILE, &top)]])), []);
    let found = linked(&[&[(FILE, &top)], &[("biomes/other.json", &other)]]);
    assert_eq!(shadows(&found), []);
    // A claim the pass accepts shadows as every higher definition does: no warning.
    let found = linked(&[&[(FILE, &plains(""))], &[(FILE, &plains(""))]]);
    assert_eq!(shadows(&found), []);
}

// The pass runs on the claiming document alone.
#[test]
fn a_shadowed_document_is_not_asked() {
    let unknown = client("1.21.130", "demo:nowhere", "");
    let found = linked(&[
        &[("biomes/top.json", &client("1.21.130", "demo:nowhere", ""))],
        &[("biomes/lower.json", &unknown)],
    ]);
    assert_eq!(
        of_biomes(&found)
            .iter()
            .filter(|told| told.0 == "core/unresolved_reference_worded")
            .map(|told| told.4.as_str())
            .collect::<Vec<_>>(),
        ["biomes/top.json"]
    );
}

#[cfg(not(all(feature = "fog", feature = "deferred_settings")))]
#[test]
fn without_the_fog_and_deferred_settings_families_a_fog_and_a_setting_are_not_asked() {
    let file = plains(
        r#""minecraft:fog_appearance": {"fog_identifier": "demo:none"},
           "minecraft:water_identifier": {"water_identifier": "demo:none"}"#,
    );
    let found = link(
        &[],
        &[
            (FILE, &file),
            (
                "biomes_client.json",
                r#"{"biomes": {"plains": {"fog_ids_to_merge": ["demo:none"]}}}"#,
            ),
        ],
    );
    assert_eq!(of_biomes(&found), []);
}

// ---- the water surface biomes_client.json puts over a client biome's ------------------------

#[cfg(feature = "biome_client_legacy")]
#[test]
fn each_pack_whose_entry_replaces_the_water_surface_is_named() {
    let biome = plains(
        r##""minecraft:water_appearance": {"surface_color": "#123456", "surface_opacity": 0.5}"##,
    );
    let found = linked(&[
        &[(
            "biomes_client.json",
            r##"{"biomes": {"default": {"water_surface_color": "#44AFF5"}}}"##,
        )],
        &[
            (FILE, &biome),
            (
                "biomes_client.json",
                r#"{"biomes": {"plains": {"water_surface_transparency": 0.2}}}"#,
            ),
        ],
    ]);
    let warning = |by: &str| {
        (
            "core/biome_client_overridden_by_biome_client_legacy",
            Severity::Info,
            Phase::Link,
            "rp 3".to_owned(),
            FILE.to_owned(),
            "minecraft:client_biome/components/minecraft:water_appearance".to_owned(),
            "pack",
            by.to_owned(),
        )
    };
    assert_eq!(of_biomes(&found), [warning("rp 2"), warning("rp 3")]);
}

#[cfg(feature = "biome_client_legacy")]
#[test]
fn entries_that_change_nothing_the_component_set_are_no_override() {
    let colored = plains(r##""minecraft:water_appearance": {"surface_color": "#123456"}"##);
    for legacy in [
        // The same colour.
        r##"{"biomes": {"default": {"water_surface_color": "#123456"}}}"##,
        // A member the component did not set.
        r#"{"biomes": {"plains": {"water_surface_transparency": 0.2}}}"#,
        // Another biome's entry.
        r##"{"biomes": {"desert": {"water_surface_color": "#000001"}}}"##,
    ] {
        let found = linked(&[&[(FILE, &colored), ("biomes_client.json", legacy)]]);
        assert_eq!(of_biomes(&found), [], "{legacy}");
    }
    // A biome without the component has nothing to override.
    let found = linked(&[&[
        (FILE, &plains("")),
        (
            "biomes_client.json",
            r##"{"biomes": {"default": {"water_surface_color": "#000001"}}}"##,
        ),
    ]]);
    assert_eq!(of_biomes(&found), []);
}

#[cfg(not(feature = "sound_bindings"))]
#[test]
fn without_the_sound_bindings_family_an_ambient_sound_is_not_asked() {
    let file = plains(r#""minecraft:ambient_sounds": {"loop": "missing.sound"}"#);
    assert_eq!(of_biomes(&link(&[], &[(FILE, &file)])), []);
}

/// The lints are no part of these rules: without them every finding above is still told.
#[test]
fn a_client_biome_of_no_biome_is_told_with_the_lints_off() {
    let file = client("1.21.130", "demo:nowhere", "");
    let found = link_with(
        &[],
        &[(FILE, &file)],
        LoadOptions::default(),
        LinkOptions {
            lints: false,
            ..Default::default()
        },
    );
    assert_eq!(
        of_biomes(&found),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            Phase::Link,
            "rp 2".to_owned(),
            FILE.to_owned(),
            IDENTIFIER.to_owned(),
            "biome",
            "demo:nowhere".to_owned()
        )]
    );
}
