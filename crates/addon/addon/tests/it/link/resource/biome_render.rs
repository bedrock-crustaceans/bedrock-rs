//! The fog and the deferred-rendering settings a client biome names, the fogs
//! `biomes_client.json` names, and the fog `biomes_client.json` puts over a client biome's.

use bedrock_addon::diagnostic::{DiagnosticDetail, Diagnostics, Phase, ReferenceHint, Severity};
use bedrock_addon::pack::LinkOptions;

use super::biome_client_biome::{
    FILE, IDENTIFIER, client, fog, linked, of_biomes, plains, shadows, texts, world,
};
use super::common::{Told, told};
use crate::link::common::{hosted, link, link_with};

const FOG_MEMBER: &str =
    "minecraft:client_biome/components/minecraft:fog_appearance/fog_identifier";

fn fogged(identifier: &str) -> String {
    plains(&format!(
        r#""minecraft:fog_appearance": {{"fog_identifier": "{identifier}"}}"#
    ))
}

/// The five settings kinds: the component (and member), the kind's name, the folder's
/// payload key and file, the word of the client's text.
const SETTINGS: [(&str, &str, &str, &str, &str); 5] = [
    (
        "water_identifier",
        "water settings",
        "minecraft:water_settings",
        "water/dusk.json",
        "water",
    ),
    (
        "lighting_identifier",
        "lighting settings",
        "minecraft:lighting_settings",
        "lighting/dusk.json",
        "lighting",
    ),
    (
        "atmosphere_identifier",
        "atmosphere settings",
        "minecraft:atmosphere_settings",
        "atmospherics/dusk.json",
        "atmosphere",
    ),
    (
        "color_grading_identifier",
        "color grading settings",
        "minecraft:color_grading_settings",
        "color_grading/dusk.json",
        "color grading",
    ),
    (
        "cubemap_identifier",
        "cubemap settings",
        "minecraft:cubemap_settings",
        "cubemaps/dusk.json",
        "cubemap",
    ),
];

/// A settings document of the payload `key` named `demo:dusk`, at a version every kind
/// has a struct for.
fn settings(key: &str) -> String {
    let version = match key {
        "minecraft:lighting_settings" => "1.26.0",
        "minecraft:color_grading_settings" => "1.21.90",
        "minecraft:cubemap_settings" => "1.21.130",
        _ => "1.26.20",
    };
    format!(
        r#"{{"format_version": "{version}", "{key}": {{"description": {{"identifier": "demo:dusk"}}}}}}"#
    )
}

fn naming(member: &str, identifier: &str) -> String {
    plains(&format!(
        r#""minecraft:{member}": {{"{member}": "{identifier}"}}"#
    ))
}

#[test]
fn a_fog_a_pack_defines_is_no_finding() {
    let found = link(
        &[],
        &[
            (FILE, &fogged("demo:mist")),
            ("fogs/mist.json", &fog("demo:mist")),
        ],
    );
    assert_eq!(of_biomes(&found), []);
}

#[test]
fn a_fog_of_the_game_is_found_with_a_host_and_missing_without_one() {
    let file = fogged("minecraft:fog_plains");
    let host = hosted(&[
        ("fog", "minecraft:fog_plains"),
        ("biome", "minecraft:plains"),
    ]);
    let found = link_with(&[], &[(FILE, &file)], host, LinkOptions::default());
    assert_eq!(of_biomes(&found), []);
    // The crate has no list of the game's fogs: without a host and without the game's
    // packs on the stack the name is missing.
    let found = link(&[], &[(FILE, &file)]);
    assert_eq!(
        of_biomes(&found)
            .iter()
            .map(|told| (told.0, told.6, told.7.as_str()))
            .collect::<Vec<_>>(),
        [(
            "core/unresolved_reference_worded",
            "fog",
            "minecraft:fog_plains"
        )]
    );
}

#[test]
fn a_fog_nothing_defines_is_an_error_with_the_clients_text() {
    let found = link(
        &[],
        &[
            (FILE, &fogged("demo:none")),
            ("fogs/mist.json", &fog("demo:mist")),
        ],
    );
    assert_eq!(
        of_biomes(&found),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            Phase::Link,
            "rp 2".to_owned(),
            FILE.to_owned(),
            FOG_MEMBER.to_owned(),
            "fog",
            "demo:none".to_owned()
        )]
    );
    let texts = texts(&found);
    assert_eq!(
        texts,
        ["fog_identifier: cannot find fog definition 'demo:none'"]
    );
}

/// The game logs the miss twice, both to the content log at the error level: the glue's
/// resolver for the fog appearance component and the link pass's validator (for
/// `fog_identifier`).
#[test]
fn a_client_biome_naming_a_missing_fog_is_reported_twice() {
    let found = link(
        &[],
        &[
            (FILE, &fogged("demo:missing")),
            ("fogs/mist.json", &fog("demo:mist")),
        ],
    );
    let told: Vec<(Severity, String)> = found
        .iter()
        .filter(|finding| finding.code.id() == "core/unresolved_reference_worded")
        .map(|finding| (finding.severity, finding.code.to_string()))
        .collect();
    assert_eq!(
        told,
        [
            (
                Severity::Error,
                "fog_identifier: cannot find fog definition 'demo:missing'".to_owned()
            ),
            (
                Severity::Error,
                "-> components -> minecraft:fog_appearance -> fog_identifier:  Missing referenced asset demo:missing".to_owned()
            ),
        ]
    );
}

#[test]
fn a_fog_is_compared_as_written() {
    // The registry has `demo:mist`; `Demo:Mist` is another name, and the finding says
    // which definition is near.
    let found = link(
        &[],
        &[
            (FILE, &fogged("Demo:Mist")),
            ("fogs/mist.json", &fog("demo:mist")),
        ],
    );
    let finding = found
        .iter()
        .find(|finding| finding.code.id() == "core/unresolved_reference_worded")
        .expect("the finding");
    assert_eq!(finding.severity, Severity::Error);
    assert!(
        matches!(
            finding.detail.as_deref(),
            Some(DiagnosticDetail::Reference { kind: "fog", id, hint: Some(ReferenceHint::CaseMismatch(near)) })
                if id == "Demo:Mist" && near == "demo:mist"
        ),
        "{finding:?}"
    );
}

#[test]
fn a_settings_identifier_a_pack_defines_is_no_finding() {
    for (member, _, key, file, _) in SETTINGS {
        let found = link(
            &[],
            &[(FILE, &naming(member, "demo:dusk")), (file, &settings(key))],
        );
        assert_eq!(of_biomes(&found), [], "{member}");
    }
}

#[test]
fn a_settings_identifier_nothing_defines_is_an_error_with_the_clients_text() {
    for (member, kind, key, file, word) in SETTINGS {
        // A definition of the kind is on the stack under another name.
        let found = link(
            &[],
            &[(FILE, &naming(member, "demo:none")), (file, &settings(key))],
        );
        assert_eq!(
            of_biomes(&found),
            [(
                "core/unresolved_reference_worded",
                Severity::Error,
                Phase::Link,
                "rp 2".to_owned(),
                FILE.to_owned(),
                format!("minecraft:client_biome/components/minecraft:{member}/{member}"),
                kind,
                "demo:none".to_owned()
            )],
            "{member}"
        );
        let texts = texts(&found);
        assert_eq!(
            texts,
            [format!(
                "{member}: cannot find {word} definition 'demo:none'"
            )]
        );
    }
}

#[test]
fn a_definition_of_another_kind_does_not_answer() {
    // `demo:dusk` is a water definition only: the lighting identifier misses it.
    let found = link(
        &[],
        &[
            (FILE, &naming("lighting_identifier", "demo:dusk")),
            ("water/dusk.json", &settings("minecraft:water_settings")),
        ],
    );
    assert_eq!(
        of_biomes(&found)
            .iter()
            .map(|told| (told.6, told.7.as_str()))
            .collect::<Vec<_>>(),
        [("lighting settings", "demo:dusk")]
    );
}

#[test]
fn a_settings_identifier_of_the_game_is_found_with_a_host_and_missing_without_one() {
    for (member, kind, ..) in SETTINGS {
        let file = naming(member, "minecraft:of_the_game");
        let list: &'static [(&'static str, &'static str)] = Box::leak(Box::new([
            (kind, "minecraft:of_the_game"),
            ("biome", "minecraft:plains"),
        ]));
        let found = link_with(&[], &[(FILE, &file)], hosted(list), LinkOptions::default());
        assert_eq!(of_biomes(&found), [], "{member}");
        let found = link(&[], &[(FILE, &file)]);
        assert_eq!(
            of_biomes(&found)
                .iter()
                .map(|told| (told.0, told.1, told.6, told.7.as_str()))
                .collect::<Vec<_>>(),
            [(
                "core/unresolved_reference_worded",
                Severity::Error,
                kind,
                "minecraft:of_the_game"
            )],
            "{member}"
        );
    }
}

#[test]
fn an_empty_settings_name_is_accepted() {
    for (member, ..) in SETTINGS {
        let found = link(&[], &[(FILE, &naming(member, ""))]);
        assert_eq!(of_biomes(&found), [], "{member}");
    }
}

// The game has the default cubemap whether or not a pack defines it.
#[test]
fn the_default_cubemap_always_exists() {
    let found = link(
        &[],
        &[(
            FILE,
            &naming("cubemap_identifier", "minecraft:default_cubemap"),
        )],
    );
    assert_eq!(of_biomes(&found), []);
    // The other four kinds have no such name.
    let found = link(
        &[],
        &[(
            FILE,
            &naming("lighting_identifier", "minecraft:default_lighting"),
        )],
    );
    assert_eq!(
        of_biomes(&found)
            .iter()
            .map(|told| (told.0, told.1, told.6, told.7.as_str()))
            .collect::<Vec<_>>(),
        [(
            "core/unresolved_reference_worded",
            Severity::Error,
            "lighting settings",
            "minecraft:default_lighting"
        )]
    );
}

#[test]
fn the_identifiers_an_upgrade_step_inserted_are_not_asked() {
    // A 1.21.40 document gets the four render identifiers of the game from the upgrade
    // (`minecraft:default_lighting`, …); no pack of this world defines them, and the
    // author wrote none.
    let old = client("1.21.40", "minecraft:plains", "");
    let set = world(&[&[(FILE, &old)]]);
    let id = bedrock_addon::id::BiomeId::parse("minecraft:plains");
    let document = set.resource.biomes_client().get(&id).expect("plains");
    assert!(
        document
            .components
            .contains::<bedrock_addon::families::biome_client::component::LightingIdentifier>()
    );
    assert_eq!(of_biomes(&set.link()), []);
    // The same identifier written by the author is asked.
    let written = client(
        "1.21.70",
        "minecraft:plains",
        r#""minecraft:lighting_identifier": {"lighting_identifier": "minecraft:default_lighting"}"#,
    );
    let found = linked(&[&[(FILE, &written)]]);
    assert_eq!(
        of_biomes(&found)
            .iter()
            .map(|told| (told.6, told.7.as_str()))
            .collect::<Vec<_>>(),
        [("lighting settings", "minecraft:default_lighting")]
    );
}

#[test]
fn a_document_refused_for_its_biome_and_its_fog_tells_its_claim_once() {
    let top = client(
        "1.21.130",
        "demo:nowhere",
        r#""minecraft:fog_appearance": {"fog_identifier": "demo:none"}"#,
    );
    let lower = client("1.21.130", "demo:nowhere", "");
    let found = linked(&[&[(FILE, &top)], &[("biomes/a.json", &lower)]]);
    assert_eq!(
        of_biomes(&found)
            .iter()
            .map(|told| (told.0, told.1, told.6, told.7.as_str()))
            .collect::<Vec<_>>(),
        [
            (
                "core/unresolved_reference_worded",
                Severity::Error,
                "biome",
                "demo:nowhere"
            ),
            (
                "core/biome_client_shadows_lower_packs",
                Severity::Info,
                "pack",
                "rp 3"
            ),
            (
                "core/unresolved_reference_worded",
                Severity::Error,
                "fog",
                "demo:none"
            ),
        ]
    );
}

#[test]
fn a_claim_refused_for_a_setting_shadows_the_packs_below() {
    let top = naming("water_identifier", "demo:none");
    let found = linked(&[&[(FILE, &top)], &[("biomes/a.json", &plains(""))]]);
    assert_eq!(
        shadows(&found),
        [(
            "rp 2".to_owned(),
            FILE.to_owned(),
            IDENTIFIER.to_owned(),
            Severity::Info,
            ": pack 'rp 3' (shadowed by a higher-priority definition)".to_owned()
        )]
    );
}

#[test]
fn a_shadowed_documents_fog_is_not_asked() {
    let found = linked(&[
        &[(FILE, &plains(""))],
        &[("biomes/lower.json", &fogged("demo:none"))],
    ]);
    assert_eq!(of_biomes(&found), []);
}

// ---- the fogs of biomes_client.json ---------------------------------------------------

const LEGACY: &str = "biomes_client.json";

#[test]
fn a_legacy_fog_a_pack_defines_is_no_finding() {
    let found = link(
        &[],
        &[
            (
                LEGACY,
                r#"{"biomes": {"plains": {"fog_ids_to_merge": ["demo:mist"]}}}"#,
            ),
            ("fogs/mist.json", &fog("demo:mist")),
        ],
    );
    assert_eq!(of_biomes(&found), []);
}

#[test]
fn a_legacy_fog_nothing_defines_is_an_information_at_its_member() {
    let found = link(
        &[],
        &[
            (
                LEGACY,
                r#"{"biomes": {"default": {"fog_ids_to_merge": ["demo:none"]},
                    "plains": {"fog_ids_to_merge": ["demo:mist", "demo:nofog", "demo:nofog"]}}}"#,
            ),
            ("fogs/mist.json", &fog("demo:mist")),
        ],
    );
    // The game resolves the fog without a content-log line (only
    // the `NonOwnerPointer` asserts): ours, an information.
    let warning = |path: &str, id: &str| {
        (
            "core/unresolved_reference",
            Severity::Info,
            Phase::Link,
            "rp 2".to_owned(),
            LEGACY.to_owned(),
            path.to_owned(),
            "fog",
            id.to_owned(),
        )
    };
    // The key as the file has it (`plains`, which the game reads as `minecraft:plains`);
    // a name is told once per entry.
    assert_eq!(
        of_biomes(&found),
        [
            warning("biomes/default/fog_ids_to_merge/0", "demo:none"),
            warning("biomes/plains/fog_ids_to_merge/1", "demo:nofog"),
        ]
    );
    // Ours: the client logs nothing.
    assert_eq!(texts(&found), ["unresolved reference"; 2]);
}

#[test]
fn a_fog_the_merge_took_from_fog_identifier_is_told_there() {
    // The lower pack has the entry, so the higher pack's `fog_identifier` becomes the
    // merged entry's one fog.
    let found = linked(&[
        &[(
            LEGACY,
            r#"{"biomes": {"minecraft:plains": {"fog_identifier": "demo:none"}}}"#,
        )],
        &[(
            LEGACY,
            r##"{"biomes": {"plains": {"water_surface_color": "#000001"}}}"##,
        )],
    ]);
    assert_eq!(
        of_biomes(&found)
            .iter()
            .filter(|told| told.0 == "core/unresolved_reference")
            .map(|told| (told.3.as_str(), told.5.as_str(), told.7.as_str()))
            .collect::<Vec<_>>(),
        [(
            "rp 2",
            "biomes/minecraft:plains/fog_identifier",
            "demo:none"
        )]
    );
}

#[test]
fn the_fogs_to_merge_are_compared_as_written_and_an_old_fogs_name_gets_minecraft() {
    let host = || hosted(&[("fog", "minecraft:mist"), ("biome", "minecraft:plains")]);
    let unresolved = |text: &str| {
        let found = link_with(&[], &[(LEGACY, text)], host(), LinkOptions::default());
        of_biomes(&found)
            .into_iter()
            .filter(|told| told.0 == "core/unresolved_reference")
            .map(|told| (told.5, told.7))
            .collect::<Vec<_>>()
    };
    // `fog_ids_to_merge`: the name as written, no namespace added.
    assert_eq!(
        unresolved(r#"{"biomes": {"plains": {"fog_ids_to_merge": ["minecraft:mist"]}}}"#),
        []
    );
    assert_eq!(
        unresolved(r#"{"biomes": {"plains": {"fog_ids_to_merge": ["mist"]}}}"#),
        [(
            "biomes/plains/fog_ids_to_merge/0".to_owned(),
            "mist".to_owned()
        )]
    );
    // An old-style fog: `fog_identifier` without a namespace is `minecraft:<name>`.
    assert_eq!(
        unresolved(
            r#"{"biomes": {"plains": {"make_back_compat_fog": true, "fog_identifier": "mist"}}}"#
        ),
        []
    );
    assert_eq!(
        unresolved(
            r#"{"biomes": {"plains": {"make_back_compat_fog": true, "fog_identifier": "haze"}}}"#
        ),
        [(
            "biomes/plains/fog_identifier".to_owned(),
            "minecraft:haze".to_owned()
        )]
    );
}

// ---- the fog biomes_client.json puts over a client biome's -----------------------------

/// The `BiomeClientOverriddenByBiomeClientLegacy` findings.
fn overrides(found: &Diagnostics) -> Vec<Told> {
    found
        .iter()
        .filter(|finding| {
            finding.code.id() == "core/biome_client_overridden_by_biome_client_legacy"
        })
        .map(told)
        .collect()
}

#[test]
fn a_legacy_entry_that_yields_fog_overrides_the_fog_appearance() {
    let mist = fog("demo:mist");
    let biome = fogged("demo:mist");
    let with = |legacy: &str| {
        let found = linked(&[
            &[(LEGACY, legacy)],
            &[(FILE, &biome), ("fogs/mist.json", &mist)],
        ]);
        overrides(&found)
    };
    // Vanilla overwrites the component's values in silence: ours, an information.
    let warning = [(
        "core/biome_client_overridden_by_biome_client_legacy",
        Severity::Info,
        Phase::Link,
        "rp 3".to_owned(),
        FILE.to_owned(),
        "minecraft:client_biome/components/minecraft:fog_appearance".to_owned(),
        "pack",
        "rp 2".to_owned(),
    )];
    // Another fog, two fogs, an old-style fog: the entry's fog replaces the component's.
    assert_eq!(
        with(r#"{"biomes": {"plains": {"fog_ids_to_merge": ["demo:other"]}}}"#),
        warning
    );
    assert_eq!(
        with(r#"{"biomes": {"plains": {"fog_ids_to_merge": ["demo:mist", "demo:mist"]}}}"#),
        warning
    );
    assert_eq!(
        with(r##"{"biomes": {"plains": {"make_back_compat_fog": true, "fog_color": "#000000"}}}"##),
        warning
    );
    // The same one fog, an entry without fog, another biome's entry, the default entry.
    for same in [
        r#"{"biomes": {"plains": {"fog_ids_to_merge": ["demo:mist"]}}}"#,
        r#"{"biomes": {"plains": {"fog_ids_to_merge": []}}}"#,
        r#"{"biomes": {"desert": {"fog_ids_to_merge": ["demo:other"]}}}"#,
        r#"{"biomes": {"default": {"fog_ids_to_merge": ["demo:other"]}}}"#,
    ] {
        assert_eq!(with(same), [], "{same}");
    }
}

#[test]
fn a_biome_without_fog_appearance_has_no_fog_to_override() {
    let found = linked(&[
        &[(
            LEGACY,
            r#"{"biomes": {"plains": {"fog_ids_to_merge": ["demo:other"]}}}"#,
        )],
        &[(FILE, &plains(""))],
    ]);
    assert_eq!(overrides(&found), []);
}
