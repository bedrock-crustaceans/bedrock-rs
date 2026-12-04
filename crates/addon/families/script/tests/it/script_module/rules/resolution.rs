//! Stage 3, resolution: the version of each module the plugin's context gets from the
//! catalog, the merges, promotions and conflicts. The fixture rows first, then a pack
//! written inline, then a large manifest and a long chain of requirements on a thread with
//! 1 MiB of stack: nothing here recurses over its input or keeps a large value in a frame.

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_script::{
    CatalogEntry, CatalogModule, ModuleCatalog, ScriptContext, ScriptDiscovery, ScriptFiles,
    ScriptModule, ScriptVersion,
};
use uuid::Uuid;

use crate::script_module::common::{brief, check, discover_with, listed, main_js, row};

#[test]
fn a_release_of_major_2_resolves_to_the_newest_of_its_major() {
    check("caret/major_2");
}

#[test]
fn a_release_of_major_1_resolves_to_the_newest_of_its_major() {
    check("caret/major_1");
}

#[test]
fn an_unshipped_major_is_an_unavailable_version() {
    check("unshipped/major_9");
}

#[test]
fn an_unshipped_minor_is_an_unavailable_version() {
    check("unshipped/minor_99");
}

#[test]
fn an_unshipped_release_candidate_is_an_unavailable_version() {
    check("unshipped/rc");
}

#[test]
fn an_unshipped_numbered_beta_is_an_unavailable_version() {
    check("unshipped/beta_1");
}

#[test]
fn an_optional_unshipped_version_still_disables_the_script() {
    check("optional_unshipped_v3");
}

#[test]
fn two_versions_of_one_major_merge() {
    check("same_major_merge/two_versions");
}

#[test]
fn the_same_version_twice_merges() {
    check("same_major_merge/twice");
}

#[test]
fn requests_in_two_majors_conflict() {
    check("cross_major_conflict");
}

#[test]
fn a_module_s_request_in_another_major_conflicts() {
    check("transitive_conflict");
}

#[test]
fn a_module_s_request_in_the_same_major_merges() {
    check("transitive_ok");
}

#[test]
fn a_beta_promotes_an_earlier_release_of_its_major() {
    check("beta_over_stable/release_first");
}

#[test]
fn a_beta_promotes_a_later_release_of_its_major() {
    check("beta_over_stable/beta_first");
}

#[test]
fn a_conflict_and_an_unavailable_version_are_both_reported() {
    check("conflict_and_unshipped");
}

#[test]
fn a_beta_promotes_the_release_a_module_requests() {
    check("beta_with_transitive_stable");
}

#[test]
fn a_module_s_beta_request_conflicts_with_a_lower_release() {
    check("transitive_beta_conflict");
}

#[test]
fn a_conflict_beside_an_unshipped_request_reads_alike_with_the_beta_apis_on_or_off() {
    // The pack of the fixture `conflict_and_unshipped`, whose probe ran in a world with the
    // experiment on.
    let path =
        crate::script_module::common::fixtures().join("conflict_and_unshipped/manifest.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let off = discover_with(&text, &main_js(), |cx| cx.beta_apis = false);
    let on = discover_with(&text, &main_js(), |cx| cx.beta_apis = true);
    assert_eq!(
        brief(off.diagnostics()),
        [
            row(
                "core/script_module_version_unavailable",
                "error",
                "dependencies/1"
            ),
            row(
                "core/script_module_version_conflict",
                "error",
                "dependencies/1"
            ),
        ]
    );
    assert_eq!(listed(off.diagnostics()), listed(on.diagnostics()));
    assert!(off.plugin().is_none() && on.plugin().is_none());
}

/// The stack of the working thread: half the default of a spawned thread.
const SMALL_STACK: usize = 1024 * 1024;

/// How long the chain of requiring modules is, and how many dependencies the manifest has.
const CHAIN: usize = 20_000;

const DEPENDENCIES: usize = 5_000;

/// `@chain/m0` requires `@chain/m1`, which requires `@chain/m2`, and so on; with `cycle` the
/// last requires the first.
fn chain(cycle: bool) -> ModuleCatalog {
    let mut catalog = ModuleCatalog::new();
    for i in 0..CHAIN {
        let mut version = CatalogEntry::new(ScriptVersion::new(1, u16::MAX, 0));
        let next = if i + 1 < CHAIN {
            Some(i + 1)
        } else {
            cycle.then_some(0)
        };
        if let Some(next) = next {
            version.requires = vec![(format!("@chain/m{next}"), ScriptVersion::new(1, 0, 0))];
        }
        catalog.insert(
            &format!("@chain/m{i}"),
            CatalogModule {
                uuid: Some(Uuid::from_u128(1000 + i as u128)),
                bindings: None,
                versions: vec![version],
            },
        );
    }
    catalog
}

/// A format-2 manifest with `DEPENDENCIES` dependencies on `@chain/m0`, each at another
/// version of major 1.
fn manifest() -> String {
    let dependencies: Vec<String> = (0..DEPENDENCIES)
        .map(|i| {
            format!(
                r#"{{ "module_name": "@chain/m0", "version": "1.{}.{}", "optional": false }}"#,
                i / 100,
                i % 100
            )
        })
        .collect();
    format!(
        r#"{{
  "format_version": 2,
  "header": {{ "name": "p", "uuid": "11111111-1111-1111-1111-111111111111", "version": [1, 0, 0],
              "min_engine_version": [1, 21, 0] }},
  "modules": [ {{ "type": "script", "uuid": "22222222-2222-2222-2222-222222222222", "version": [3, 2, 1],
                 "entry": "scripts/main.js" }} ],
  "dependencies": [{}]
}}"#,
        dependencies.join(",\n")
    )
}

fn on_a_small_stack(work: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(work)
        .expect("a thread")
        .join()
        .expect("the work finishes");
}

fn discover_the_large_pack(cycle: bool) {
    let text = manifest();
    let document = ScriptModule::parse(
        &PackPath::from_static("manifest.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("refused: {:?}", rejected.diagnostics.first_error()));
    // One finding per dependency: the legacy reader ignores `optional`.
    assert_eq!(document.diagnostics().len(), DEPENDENCIES);
    let module = document.into_value().expect("a script module");
    assert_eq!(module.dependencies.len(), DEPENDENCIES);
    let catalog = chain(cycle);
    let found = ScriptDiscovery::new(&catalog).discover(
        &module,
        &ScriptFiles::from_members(["main.js"]),
        &ScriptContext::default(),
    );
    assert!(
        !found.diagnostics().has_errors(),
        "{:?}",
        found.diagnostics().first_error()
    );
    let plugin = found.plugin().expect("the script runs");
    assert_eq!(plugin.dependencies.len(), DEPENDENCIES);
    assert!(
        plugin
            .dependencies
            .iter()
            .all(|d| d.resolved == ScriptVersion::new(1, u16::MAX, 0))
    );
}

#[test]
fn a_large_manifest_and_a_long_chain_fit_a_small_stack() {
    on_a_small_stack(|| discover_the_large_pack(false));
}

#[test]
fn a_cycle_of_requirements_ends_on_a_small_stack() {
    on_a_small_stack(|| discover_the_large_pack(true));
}
