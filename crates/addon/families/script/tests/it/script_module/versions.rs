//! The manifest's format and the engine: the relaxed version form (`"2.0"`) of format 3,
//! accepted from engine 1.26.30, and the script module of a format-0 manifest.

use bedrock_addon_core::diagnostic::{Disposition, Kind};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_script::ScriptModule;

use crate::script_module::common::{
    BDS_ENGINE, Brief, JS, brief, check, comprehensive, engine, parse, row,
};

#[test]
fn the_relaxed_form_resolves_on_1_26_36() {
    check("version_relaxed_v3/engine_1_26_36");
}

#[test]
fn the_relaxed_form_resolves_from_1_26_30() {
    check("version_relaxed_v3/engine_1_26_30");
}

#[test]
fn the_relaxed_form_in_a_pack_for_an_older_engine_is_noted() {
    check("version_relaxed_v3/engine_1_26_36_older_pack");
}

#[test]
fn the_relaxed_form_is_refused_on_1_26_20() {
    check("version_relaxed_v3/engine_1_26_20");
}

#[test]
fn the_relaxed_form_is_refused_on_1_26_29() {
    check("version_relaxed_v3/engine_1_26_29");
}

/// The format-3 manifest of a pack for `min_engine` with one dependency on
/// `@minecraft/server` at `version`.
fn relaxed(min_engine: &str, version: &str) -> String {
    comprehensive(
        "p",
        JS,
        &format!(r#"{{ "module_name": "@minecraft/server", "version": "{version}" }}"#),
    )
    .replace("1.26.30", min_engine)
}

/// Stage 1 of `text` on the engine `engine_version`: the findings of the loaded manifest, or
/// of its refusal.
fn at(text: &str, engine_version: FormatVersion) -> Result<Vec<Brief>, Vec<Brief>> {
    ScriptModule::parse(
        &PackPath::from_static("manifest.json"),
        text.as_bytes(),
        &engine(engine_version),
    )
    .map(|document| brief(document.diagnostics()))
    .map_err(|rejected| brief(&rejected.diagnostics))
}

#[test]
fn a_pack_for_an_engine_below_1_26_30_is_noted_for_the_relaxed_form() {
    // The pack's own engine: 1.26.29 is below, 1.26.30 is not.
    let warning = row("core/field_since_engine", "info", "dependencies/0/version");
    assert_eq!(
        at(&relaxed("1.26.29", "2.0"), BDS_ENGINE),
        Ok(vec![warning.clone()])
    );
    assert_eq!(at(&relaxed("1.26.30", "2.0"), BDS_ENGINE), Ok(vec![]));
    assert_eq!(at(&relaxed("1.26.29", "2"), BDS_ENGINE), Ok(vec![warning]));
}

#[test]
fn a_full_version_or_a_selector_is_no_relaxed_form_on_any_engine() {
    for version in [
        "2.0.0",
        "2.0.0-beta",
        "2.0.0+abc",
        "beta",
        "alpha",
        "internal",
    ] {
        let old = FormatVersion::new(1, 26, 20);
        assert_eq!(
            at(&relaxed("1.26.20", version), old),
            Ok(vec![]),
            "{version}"
        );
    }
}

#[test]
fn an_engine_below_1_26_30_refuses_the_relaxed_form() {
    let error = row(
        "core/dependency_invalid_version",
        "error",
        "dependencies/0/version",
    );
    assert_eq!(
        at(&relaxed("1.26.20", "2.0"), FormatVersion::new(1, 26, 29)),
        Err(vec![error])
    );
    assert_eq!(
        at(&relaxed("1.26.30", "2.0"), FormatVersion::new(1, 26, 30)),
        Ok(vec![])
    );
}

#[test]
fn a_format_0_manifest_has_its_script_module_in_the_header_and_no_dependencies() {
    let text = r#"{
  "format_version": 0,
  "header": {
    "name": "Old Pack", "pack_id": "11111111-1111-1111-1111-111111111111", "packs_version": [1, 0, 0],
    "modules": [ { "type": "script", "uuid": "22222222-2222-2222-2222-222222222222", "version": [3, 2, 1],
                   "entry": "scripts/main.js" } ]
  },
  "dependencies": [ { "module_name": "@minecraft/server", "version": "beta", "optional": true } ]
}"#;
    let (module, diagnostics) = parse(text).expect("loads");
    let module = module.expect("a script module");
    assert_eq!(module.path.to_string(), "header/modules/0");
    assert!(
        module.dependencies.is_empty(),
        "format 0 reads no dependencies"
    );
    assert!(
        !diagnostics
            .iter()
            .any(|d| d.code.kind() == Kind::UnknownMember(Disposition::Ignored)),
        "nothing of the unread dependencies is reported: {diagnostics:?}"
    );
}
