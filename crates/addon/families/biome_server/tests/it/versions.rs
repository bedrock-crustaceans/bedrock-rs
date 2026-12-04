//! `format_version` handling: the chain and what each version selects, the floor and its hints,
//! the ceiling, pre-releases, the forms a version is written in, the world gate and the beta
//! gate.

use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{
    BaseGameVersion, ENGINE_VERSION, FormatVersion, FormatVersionInput, MinEngineVersion,
    SemVersion,
};
use bedrock_addon_core::versioning::{
    Family, MissingVersion, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_biome_server::Beta;
use bedrock_addon_family_biome_server::history::{BiomeFamily, BiomeHistory};

use super::common::{
    base_game, beta_apis, beta_with_an_attribute, biome, context, empty_beta, engine, fixture,
    fixtures, has, load, load_beta, loads, noise_gradient_builders, only, path, rejected,
    vanilla_plains, with,
};

/// The chain's versions, in order.
const VERSIONS: [(u16, u16, u16); 4] = [(1, 21, 110), (1, 21, 120), (1, 26, 0), (1, 26, 30)];

/// What `version` selects.
fn selects(version: &str) -> Selection {
    select::<BiomeFamily>(&FormatVersionInput::parse(version).expect("a version"))
}

#[test]
fn the_chain_is_contiguous_and_ends_at_1_26_30_with_a_beta_struct() {
    const HAS_BETA: bool = <BiomeHistory as VersionChain<BiomeFamily>>::HAS_BETA;

    check_chain::<BiomeFamily>().expect("the chain is well formed");
    let versions: Vec<_> = VERSIONS
        .iter()
        .map(|&(a, b, c)| FormatVersion::new(a, b, c))
        .collect();
    assert_eq!(
        <BiomeHistory as VersionChain<BiomeFamily>>::VERSIONS,
        versions.as_slice()
    );
    let has_beta = HAS_BETA;
    assert!(has_beta);
    assert_eq!(
        <BiomeFamily as Family>::RANGE_MODEL,
        RangeModel::ClosedToEngine
    );
    assert_eq!(
        <BiomeFamily as Family>::FLOOR,
        FormatVersion::new(1, 21, 110)
    );
}

#[test]
fn each_version_selects_the_struct_whose_range_holds_it() {
    for (index, &(a, b, c)) in VERSIONS.iter().enumerate() {
        assert_eq!(selects(&format!("{a}.{b}.{c}")), Selection::Struct(index));
    }
    assert_eq!(selects("1.21.115"), Selection::Struct(0));
    assert_eq!(selects("1.21.130"), Selection::Struct(1));
    assert_eq!(selects("1.26.10"), Selection::Struct(2));
    // vanilla's own 1.26.50 files parse as 1.26.30, up to the engine.
    assert_eq!(selects("1.26.50"), Selection::Struct(3));
    assert_eq!(selects(&ENGINE_VERSION.to_string()), Selection::Struct(3));
    assert_eq!(selects("1.26.61"), Selection::Unsupported);
    assert_eq!(selects("1.21.100"), Selection::BelowFloor);
    // A pre-release of the floor is below it.
    assert_eq!(selects("1.21.110-beta.1"), Selection::BelowFloor);
}

#[test]
fn above_the_engine_there_is_no_parser() {
    let found = rejected(&biome("1.26.61", "test:x", ""), &context());
    assert!(has(
        &found,
        |c| c.is(&codes::NO_PARSER_FOR_VERSION),
        Severity::Error,
        "unsupported version: no parser available for version 1.26.61"
    ));
}

#[test]
fn a_prerelease_loads_through_the_struct_below_it_with_an_info() {
    let document = loads(&biome("1.26.0-beta.2", "test:x", ""), &context());
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 120));
    assert!(
        document
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/prerelease_format_version")
                && f.severity == Severity::Info)
    );
}

/// `1.21.120-beta.1` sorts below 1.21.120, so the legacy struct reads it from the whole text,
/// as it reads every document below the envelope minimum.
#[test]
fn a_prerelease_of_1_21_120_is_read_by_the_1_21_110_struct() {
    let document = loads(&biome("1.21.120-beta.1", "test:x", ""), &context());
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 110));
    assert_eq!(document.value().description.identifier.as_str(), "test:x");
}

/// The `UnsupportedVersion` "no parser available" error of `version`, then our hint.
#[track_caller]
fn below_floor(diagnostics: &Diagnostics, version: &str) -> Code {
    let unsupported = with(diagnostics, |c| c.is(&codes::NO_PARSER_FOR_VERSION));
    assert_eq!(unsupported.len(), 1, "{diagnostics:#?}");
    assert_eq!(unsupported[0].severity, Severity::Error);
    assert_eq!(
        unsupported[0].code.to_string(),
        format!("unsupported version: no parser available for version {version}")
    );
    let hints = with(diagnostics, |c| {
        matches!(
            c.id(),
            "core/biome_format_hint_experimental"
                | "core/biome_format_hint_experimental_surface"
                | "core/biome_format_hint_legacy"
        )
    });
    assert_eq!(hints.len(), 1, "one hint: {diagnostics:#?}");
    assert_eq!(hints[0].severity, Severity::Info);
    hints[0].code.clone()
}

/// The 1.12 shape (one root member named after the biome, its
/// `format_version` inside) is below the floor, with the 1.12 hint; nothing loads.
// The input of the game's own test for a 1.12-format biome file, rebuilt from its description.
#[test]
fn a_1_12_biome_keyed_by_its_name_is_below_the_floor_with_the_legacy_hint() {
    let found = rejected(
        &fixture("below_floor/plains_1_12_0_name_keyed.json"),
        &context(),
    );
    let hint = below_floor(&found, "1.12.0");
    assert_eq!(hint, Code::from(&codes::BIOME_FORMAT_HINT_LEGACY));
}

/// Format 1.13.0 (tags as empty components) is below the floor,
/// with the experimental-format hint.
#[test]
fn a_1_13_0_biome_is_below_the_floor_with_the_experimental_hint() {
    let found = rejected(
        &fixture("below_floor/plains_1_13_0_tag_components.json"),
        &context(),
    );
    let hint = below_floor(&found, "1.13.0");
    assert_eq!(
        hint,
        codes::BIOME_FORMAT_HINT_EXPERIMENTAL.with([FormatVersion::new(1, 13, 0).to_string()])
    );
}

/// Format 1.20.60 (`minecraft:tags`) is below the floor, with the hint.
#[test]
fn a_1_20_60_biome_is_below_the_floor_with_the_experimental_hint() {
    let found = rejected(&fixture("below_floor/plains_1_20_60_tags.json"), &context());
    let hint = below_floor(&found, "1.20.60");
    assert_eq!(
        hint,
        codes::BIOME_FORMAT_HINT_EXPERIMENTAL.with([FormatVersion::new(1, 20, 60).to_string()])
    );
}

/// A 1.20.60 vanilla `mesa` with `minecraft:mesa_surface` is
/// below the floor; the hint names the surface components.
// Rebuilt from the vanilla 1.21.110 `mesa.biome.json` (the 1.21.90 file is not in the corpus).
#[test]
fn a_1_20_60_biome_with_surface_components_gets_the_surface_hint() {
    let found = rejected(
        &fixture("below_floor/mesa_1_20_60_surface_components.biome.json"),
        &context(),
    );
    let hint = below_floor(&found, "1.20.60");
    assert_eq!(
        hint,
        codes::BIOME_FORMAT_HINT_EXPERIMENTAL_SURFACE
            .with([FormatVersion::new(1, 20, 60).to_string()])
    );
    assert!(hint.to_string().ends_with(
        "and replace minecraft:surface_parameters / minecraft:*_surface with minecraft:surface_builder)"
    ));
}

/// Our hint texts.
#[test]
fn the_below_floor_hints_render_their_texts() {
    assert_eq!(
        codes::BIOME_FORMAT_HINT_LEGACY.template(),
        "biome files in the 1.12 format are no longer supported; use the minecraft:biome document format with format_version 1.21.110 or higher"
    );
    assert_eq!(
        codes::BIOME_FORMAT_HINT_EXPERIMENTAL
            .with([FormatVersion::new(1, 20, 60).to_string()])
            .to_string(),
        "biome format 1.20.60 was experimental and is not loaded; set format_version to 1.21.110 (move climate ash/white_ash/red_spores/blue_spores to the client biome's minecraft:precipitation)"
    );
    assert_eq!(
        codes::BIOME_FORMAT_HINT_EXPERIMENTAL_SURFACE
            .with([FormatVersion::new(1, 20, 60).to_string()])
            .to_string(),
        "biome format 1.20.60 was experimental and is not loaded; set format_version to 1.21.110 (move climate ash/white_ash/red_spores/blue_spores to the client biome's minecraft:precipitation and replace minecraft:surface_parameters / minecraft:*_surface with minecraft:surface_builder)"
    );
}

// The format hint reads the copy that stands. A doubled
// payload whose first copy alone has surface components gets the hint without the surface
// sentence.
#[test]
fn the_format_hint_reads_the_last_copy_of_a_doubled_payload() {
    let text = r#"{"format_version": "1.13.0", "minecraft:biome": {"description": {"identifier": "demo:x"}, "components": {"minecraft:surface_parameters": {}}}, "minecraft:biome": {"description": {"identifier": "demo:x"}, "components": {}}}"#;
    let d = rejected(text, &context());
    let hints: Vec<_> = d
        .iter()
        .filter_map(|f| {
            if f.code.is(&codes::BIOME_FORMAT_HINT_EXPERIMENTAL_SURFACE) {
                Some(true)
            } else if f.code.is(&codes::BIOME_FORMAT_HINT_EXPERIMENTAL)
                || f.code.is(&codes::BIOME_FORMAT_HINT_LEGACY)
            {
                Some(false)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(hints, [false], "{d:#?}");
}

/// The engine's inputs below the floor 1.21.110: no slice parses them, "unsupported version: no
/// parser available for version ", with the format hint.
#[test]
fn the_engine_s_biomes_below_the_floor_are_refused() {
    for name in ["climate_1_20_60.json", "climate_1_13_0.json"] {
        let found = rejected(&engine(name), &context());
        only(
            &found,
            |c| matches!(c.id(), "core/no_parser_for_version"),
            "format_version",
        );
        assert!(
            found
                .iter()
                .any(|d| matches!(d.code.id(), "core/biome_format_hint_experimental")),
            "{name}"
        );
    }
}

/// A biome without `format_version` is refused with the one error, not read at the floor
/// (`MissingVersion::Reject`).
#[test]
fn a_biome_without_a_format_version_is_refused() {
    assert!(matches!(
        <BiomeFamily as Family>::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
    let found = rejected(
        r#"{"minecraft:biome": {"description": {"identifier": "test:x"}, "components": {}}}"#,
        &context(),
    );
    assert!(has(
        &found,
        |c| matches!(c.id(), "core/no_valid_version"),
        Severity::Error,
        "no valid version passed by the caller or found in the input"
    ));
    assert_eq!(found.len(), 1, "{found:#?}");
}

/// The engine's inputs without `format_version` are refused: "no valid version passed by the
/// caller or found in the input" (`MissingVersion::Reject`).
#[test]
fn the_engine_s_biomes_without_a_version_are_refused() {
    for name in [
        "tags_as_components_without_a_version.json",
        "capitalised_the_end_without_a_version.json",
        "the_end_without_a_version.json",
        "no_description_without_a_version.json",
        "tags_without_a_version.json",
    ] {
        let found = rejected(&engine(name), &context());
        only(&found, |c| matches!(c.id(), "core/no_valid_version"), "");
    }
}

#[test]
fn a_malformed_format_version_is_refused() {
    let text = vanilla_plains().replacen(r#""1.21.110""#, r#""abc""#, 1);
    let found = rejected(&text, &context());
    assert!(
        has(
            &found,
            |c| matches!(c.id(), "core/malformed_format_version"),
            Severity::Error,
            "Malformed format version"
        ),
        "{found:#?}"
    );
}

/// The number `1.21` is read as its text, 1.21.0, which is below the floor.
#[test]
fn the_number_1_21_is_read_as_1_21_0_below_the_floor() {
    let text = vanilla_plains().replacen(r#""1.21.110""#, "1.21", 1);
    let found = rejected(&text, &context());
    assert!(
        has(
            &found,
            |c| c.is(&codes::NO_PARSER_FOR_VERSION),
            Severity::Error,
            "unsupported version: no parser available for version 1.21.0"
        ),
        "{found:#?}"
    );
}

/// The game's document input: the version is the first
/// textual `format_version`, a number read as its text: `1.26` is 1.26.0, read by its struct.
#[test]
fn the_version_is_read_as_minecraft_document_input_reads_it() {
    let text = biome("X", "test:x", "").replace(r#""X""#, "1.26");
    let document = loads(&text, &context());
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 0))
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 0));
}

/// A 1.26.0 biome with `[1, 26, 0]` loads as 1.26.0.
#[test]
fn an_array_format_version_of_1_26_0_is_read() {
    let arrayed = biome("1.26.0", "test:arrayed", "").replacen(r#""1.26.0""#, "[1, 26, 0]", 1);
    let document = loads(&arrayed, &context());
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 0));
}

/// The context `cx` in a world of base-game version 1.21.100.
fn world_1_21_100(mut cx: LoadContext) -> LoadContext {
    cx.world_base_game_version = BaseGameVersion::new(SemVersion::new(1, 21, 100));
    cx
}

/// A 1.21.110 biome in a pack other than a base-game pack, in a world of base-game version
/// 1.21.100, is skipped with vanilla's message, before it is read.
#[test]
fn a_custom_biome_in_a_world_below_1_21_110_is_skipped() {
    let found = rejected(&vanilla_plains(), &world_1_21_100(context()));
    assert!(has(
        &found,
        |c| matches!(c.id(), "biome_server/world_gate"),
        Severity::Error,
        "Custom Biomes can only be added for world versions 1.21.110 and up!"
    ));
    assert_eq!(found.len(), 1, "skipped before it is read: {found:#?}");
}

#[test]
fn a_base_game_pack_s_biome_loads_in_a_world_below_1_21_110() {
    loads(&vanilla_plains(), &world_1_21_100(base_game()));
}

#[test]
fn a_world_at_1_21_110_takes_a_custom_biome() {
    let mut at_floor = context();
    at_floor.world_base_game_version = BaseGameVersion::new(SemVersion::new(1, 21, 110));
    loads(&vanilla_plains(), &at_floor);
}

/// At 1.26.0 `minecraft:noise_gradient` is no builder type and rejects the document.
#[test]
fn the_noise_gradient_is_no_builder_type_at_1_26_0() {
    let found = rejected(&noise_gradient_builders("1.26.0"), &context());
    let rejection = with(&found, |c| matches!(c.id(), "core/invalid_enum_value"));
    assert_eq!(rejection.len(), 1, "{found:#?}");
    assert_eq!(rejection[0].severity, Severity::Error);
    assert_eq!(
        rejection[0].location.json_path.to_string(),
        "minecraft:biome/components/minecraft:surface_builder/builder/type"
    );
}

/// No gate reads the pack's `min_engine_version`.
#[test]
fn the_pack_s_min_engine_version_gates_nothing() {
    let text = biome(
        "1.26.30",
        "test:x",
        r#""minecraft:subsurface_builder": {"builder": {"type": "minecraft:the_end"}}"#,
    );
    for engine in [(1, 13, 0), (1, 21, 110), (1, 26, 50)] {
        let mut cx = context();
        cx.min_engine_version = Some(MinEngineVersion::new(engine.0, engine.1, engine.2));
        let document = loads(&text, &cx);
        assert!(document.diagnostics().is_empty(), "{engine:?}");
    }
}

/// `"beta"` loads from a base-game pack or with Beta APIs, and is refused otherwise with the
/// game's one error.
#[test]
fn the_beta_format_version_needs_a_base_game_pack_or_beta_apis() {
    let text = empty_beta();
    assert!(load_beta(&text, &base_game()).is_ok());
    assert!(load_beta(&text, &beta_apis()).is_ok());
    let found = load_beta(&text, &context()).expect_err("refused");
    assert!(has(
        &found.diagnostics,
        |c| matches!(c.id(), "core/beta_format_version"),
        Severity::Error,
        "Using a beta format_version is only allowed for base packs or when the BetaApis toggle is enabled."
    ));
    assert_eq!(found.diagnostics.len(), 1);
}

/// With Beta APIs a beta biome loads from any pack, as it does from a base-game pack.
#[test]
fn a_beta_biome_loads_with_beta_apis_from_any_pack() {
    let text = beta_with_an_attribute();
    let beta = load_beta(&text, &base_game()).expect("a beta biome");
    let with_toggle = Beta::parse(&path(), text.as_bytes(), &beta_apis())
        .expect("Beta APIs allow it from any pack");
    assert_eq!(with_toggle.value(), beta.value());
}

/// `Biome::parse` takes no beta document.
#[test]
fn the_stable_biome_takes_no_beta_document() {
    let found = load(&beta_with_an_attribute(), &base_game()).expect_err("refused");
    assert!(
        has(
            &found.diagnostics,
            |c| c.is(&codes::NO_PARSER_FOR_VERSION),
            Severity::Error,
            "unsupported version: no parser available for version beta"
        ),
        "{:#?}",
        found.diagnostics
    );
}

/// Retail 1.26.45's `"beta"` overrides are refused from a pack other than a base-game pack
/// without Beta APIs.
#[test]
fn the_retail_beta_overrides_are_refused_outside_a_base_game_pack() {
    for (name, text) in fixtures("retail_beta_overrides") {
        let refused = load_beta(&text, &context()).expect_err("refused");
        assert!(
            has(
                &refused.diagnostics,
                |c| matches!(c.id(), "core/beta_format_version"),
                Severity::Error,
                "Using a beta format_version is only allowed for base packs or when the BetaApis toggle is enabled."
            ),
            "{name}"
        );
    }
}
