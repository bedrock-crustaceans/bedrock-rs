//! Vanilla smoke for blocks: the block documents of the sample packs' `behavior_pack/` and of
//! the server install's behaviour packs load through the `Driver` with zero error-level
//! diagnostics, but for the sample wool blocks that carry two members the 1.26.70 build no
//! longer binds; MCB documents (baked documents the loaders do not decode) are counted,
//! not failed. The behaviour packs of client install B are loaded too and their findings
//! printed.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std smoke::block_server::`;
//! without the variable every test skips.

use crate::common;

use bedrock_addon::diagnostic::codes as core_codes;
use std::collections::BTreeMap;
use std::path::PathBuf;

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::{LoadOptions, StackOptions};
use bedrock_addon::pack::{Pack, PackOrigin, PackRepository};
use bedrock_addon_std::{DirSource, Driver};

use bedrock_addon_test_support::pack_roots;
use common::game_files;
use common::world::{base_game_driver, base_game_world};

/// What a load found: blocks loaded, rejected files, MCB documents, error-level findings.
struct Outcome {
    blocks: usize,
    rejected: usize,
    mcb: usize,
    errors: Vec<String>,
    /// Each of `errors` as its file, JSON path and code id, in the same order.
    error_keys: Vec<(String, String, &'static str)>,
    /// Warnings by path and code, for the report.
    warnings: Vec<String>,
    /// The warnings counted by code name.
    warnings_by_code: BTreeMap<&'static str, usize>,
}

/// The block MCB documents on disk below the pack roots `roots` (`blocks/` and the `blocks`
/// brarchive), counted with the game-files helper.
fn block_mcb(roots: &[PathBuf]) -> game_files::McbCount {
    game_files::mcb_in(roots, &["blocks"], false)
}

/// Loads the behaviour stack of `repository` with `driver` and collects the block findings; an
/// `UnsupportedFileFormat` finding is an MCB document as long as the helper counted as many
/// on disk below `roots`, an error otherwise.
fn load_blocks(driver: &Driver, repository: &PackRepository, roots: &[PathBuf]) -> Outcome {
    let on_disk = block_mcb(roots).total();
    let stacks = driver
        .load_stacks(
            repository.stacks(
                &base_game_world(repository, &LoadOptions::default()),
                LoadOptions::default(),
            ),
            StackOptions::default(),
        )
        .expect("the stacks load");
    let blocks = stacks.behavior.blocks_server();
    let mut mcb = 0;
    let mut errors = Vec::new();
    let mut error_keys = Vec::new();
    let mut warnings = Vec::new();
    for finding in blocks.diagnostics() {
        if finding.severity == Severity::Warning {
            warnings.push(format!("{} {}", finding.location.json_path, finding.code));
        }
        if finding.severity < Severity::Error {
            continue;
        }
        if finding.is(&core_codes::UNSUPPORTED_FILE_FORMAT) && mcb < on_disk {
            mcb += 1;
            continue;
        }
        let file = finding
            .location
            .path
            .as_ref()
            .map_or_default(std::string::ToString::to_string);
        errors.push(format!(
            "{file} {} {} {}",
            finding.location.json_path,
            finding.code,
            format_args!("{:?}", finding.code),
        ));
        error_keys.push((
            file,
            finding.location.json_path.to_string(),
            finding.code.id(),
        ));
    }
    Outcome {
        blocks: blocks.len(),
        rejected: blocks.rejected().len(),
        mcb,
        errors,
        error_keys,
        warnings,
        warnings_by_code: game_files::warnings_by_code(blocks.diagnostics()),
    }
}

/// Prints the source's line and requires no error outside MCB documents; the warnings by
/// code are `warnings`, exactly.
fn report(source: &str, outcome: &Outcome, strict: bool, warnings: &[(&str, usize)]) {
    eprintln!(
        "{source}: {} blocks, {} rejected, {} MCB documents, {} errors, {} warnings",
        outcome.blocks,
        outcome.rejected,
        outcome.mcb,
        outcome.errors.len(),
        outcome.warnings.len()
    );
    let mut kinds: Vec<(&String, usize)> = Vec::new();
    for warning in &outcome.warnings {
        match kinds.iter_mut().find(|(kind, _)| *kind == warning) {
            Some((_, count)) => *count += 1,
            None => kinds.push((warning, 1)),
        }
    }
    for (warning, count) in kinds {
        eprintln!("  {count} × warning: {warning}");
    }
    for error in &outcome.errors {
        eprintln!("  {error}");
    }
    if strict {
        assert!(outcome.errors.is_empty(), "{source}: {:#?}", outcome.errors);
    }
    game_files::assert_warnings(source, &outcome.warnings_by_code, warnings);
}

#[test]
fn sample_packs_blocks_load_without_errors() {
    let samples = skip!(game_files::SAMPLE_PACKS);
    let mut driver = base_game_driver();
    let pack: Pack = driver
        .pack_dir(samples.join("behavior_pack"))
        .expect("the behaviour pack opens");
    let resource: Pack = driver
        .pack_dir(samples.join("resource_pack"))
        .expect("its resource pack opens");
    let mut repository = PackRepository::new();
    repository.add_pack(pack, PackOrigin::Package);
    repository.add_pack(resource, PackOrigin::Package);
    let mut outcome = load_blocks(&driver, &repository, &[samples.join("behavior_pack")]);
    // The 48 wool slabs, stairs and double slabs of the samples (1.26.50) state their vibration
    // behaviour with `can_dampen_vibrations` and `can_occlude_vibrations` of
    // `internal_vanilla_data`. The 1.26.70 build binds neither (its own copies of these files
    // use the `vibration_properties` component), so each member is an unknown member of the
    // strict base-game data and the block is refused. Nothing else is an error.
    let vibration = |(file, path, code): &(String, String, &str)| {
        file.starts_with("blocks/")
            && file.contains("_wool_")
            && *code == "core/unrecognized_field"
            && [
                "minecraft:block/description/internal_vanilla_data/can_dampen_vibrations",
                "minecraft:block/description/internal_vanilla_data/can_occlude_vibrations",
            ]
            .contains(&path.as_str())
    };
    let mut wool = BTreeMap::<&str, usize>::new();
    for key in outcome.error_keys.iter().filter(|key| vibration(key)) {
        *wool.entry(key.0.as_str()).or_insert(0) += 1;
    }
    assert!(wool.values().all(|count| *count == 2), "{wool:#?}");
    let wool = wool.len();
    let (keys, errors) = (
        outcome.error_keys.clone(),
        std::mem::take(&mut outcome.errors),
    );
    outcome.errors = keys
        .iter()
        .zip(errors)
        .filter_map(|(key, error)| (!vibration(key)).then_some(error))
        .collect();
    assert_eq!(
        (wool, outcome.errors.len()),
        (48, 0),
        "{:#?}",
        outcome.errors
    );
    assert_eq!((outcome.blocks, outcome.rejected), (50, 48));
    // No `particle_count` warning is raised: the game's gate is the format version alone, and
    // The sample packs are 1.21.90 or newer.
    report("sample packs", &outcome, true, &[]);
}

#[test]
fn server_install_behavior_packs_blocks_load_without_errors() {
    let server = skip!(game_files::SERVER_INSTALL);
    let mut driver = base_game_driver();
    let repository = driver
        .repository([DirSource::packs(
            server.join("behavior_packs"),
            PackOrigin::Package,
        )])
        .expect("the repository");
    let outcome = load_blocks(
        &driver,
        &repository,
        &pack_roots(&server.join("behavior_packs")),
    );
    report("server install", &outcome, true, &[]);
}

#[test]
fn client_install_b_behavior_packs_blocks_load() {
    let client = skip!(game_files::CLIENT_INSTALL_B);
    let mut driver = base_game_driver();
    let repository = driver
        .repository([DirSource::packs(
            client.join("behavior_packs"),
            PackOrigin::Package,
        )])
        .expect("the repository");
    let outcome = load_blocks(
        &driver,
        &repository,
        &pack_roots(&client.join("behavior_packs")),
    );
    report(
        "client install B",
        &outcome,
        false,
        // No `particle_count` warning is raised (the gate is the format version alone); the 48
        // `FieldSinceEngine` findings are informations of the crate's own (the game is silent
        // about them), so no warning is left.
        &[],
    );
}

/// Every block occurrence of the Molang pairs file (the packs of client install B)
/// loads with the pair's text and raw version.
#[test]
fn molang_pairs_block_conditions_load_with_their_text_and_version() {
    use bedrock_addon::json::Value;
    let client = skip!(game_files::CLIENT_INSTALL_B);
    let pairs_path = skip!(game_files::MOLANG_PAIRS);
    let pairs: Value =
        bedrock_addon::json::from_str_jsonc(&std::fs::read_to_string(pairs_path).unwrap())
            .expect("JSON");
    let mut driver = base_game_driver();
    let repository = driver
        .repository([DirSource::packs(
            client.join("behavior_packs"),
            PackOrigin::Package,
        )])
        .expect("the repository");
    let stacks = driver
        .load_stacks(
            repository.stacks(
                &base_game_world(&repository, &LoadOptions::default()),
                LoadOptions::default(),
            ),
            StackOptions::default(),
        )
        .expect("the stacks load");
    let blocks = stacks.behavior.blocks_server();
    let member =
        |value: &Value, key: &str| -> Option<Value> { value.as_object()?.get(key).cloned() };
    let text = |value: Option<Value>| value.and_then(|v| v.as_str().map(str::to_owned));
    let mut checked = 0;
    for pair in &member(&pairs, "pairs")
        .and_then(|p| p.as_array().cloned())
        .unwrap_or_default()
    {
        let expression = text(member(pair, "expr")).unwrap_or_default();
        for occurrence in &member(pair, "occurrences")
            .and_then(|o| o.as_array().cloned())
            .unwrap_or_default()
        {
            if text(member(occurrence, "family")).as_deref() != Some("blocks") {
                continue;
            }
            let file = text(member(occurrence, "file")).unwrap_or_default();
            let pointer = text(member(occurrence, "pointer")).unwrap_or_default();
            let version = member(occurrence, "version_effective")
                .and_then(|v| v.as_i64())
                .expect("a version");
            let index: usize = pointer
                .strip_prefix("/minecraft:block/permutations/")
                .and_then(|rest| rest.strip_suffix("/condition"))
                .and_then(|i| i.parse().ok())
                .unwrap_or_else(|| panic!("a condition pointer: {pointer}"));
            let (_, block) = blocks
                .iter()
                .find(|(_, b)| b.origin().path.as_str() == file)
                .unwrap_or_else(|| panic!("{file} is loaded"));
            let source = block.permutations[index]
                .condition
                .source()
                .unwrap_or_else(|| panic!("{file} {pointer}: an expression"));
            assert_eq!(source.as_str(), expression, "{file} {pointer}");
            assert_eq!(
                source.raw_version().map(|v| i64::from(v.0)),
                Some(version),
                "{file} {pointer}"
            );
            checked += 1;
        }
    }
    eprintln!("Molang pairs: {checked} block occurrences checked");
    assert!(checked > 0);
}
