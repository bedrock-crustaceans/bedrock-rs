//! The dependencies: packs and native modules, in the legacy and the format-3 reader.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::SemVersion;
use bedrock_addon_manifest::{Dependency, NativeModuleVersion};

use crate::common::{format_2, format_3, has, loads, rejected};

/// Two native module dependencies of a format-3 manifest: a relaxed version with `optional`,
/// and the `beta` selector.
const FORMAT_3_NATIVE: &str = r#",
  "dependencies": [
    { "module_name": "@minecraft/server", "version": "2.0", "optional": true },
    { "module_name": "@minecraft/server-ui", "version": "beta" }
  ]"#;

#[test]
fn a_format_3_manifest_reads_its_native_module_dependencies() {
    let document = loads(&format_3("", FORMAT_3_NATIVE));
    assert_eq!(
        document.dependencies,
        [
            Dependency::NativeModule {
                module_name: "@minecraft/server".to_owned(),
                version: NativeModuleVersion::Version(SemVersion::new(2, 0, 0)),
                optional: Some(true),
            },
            Dependency::NativeModule {
                module_name: "@minecraft/server-ui".to_owned(),
                version: NativeModuleVersion::LatestBeta,
                optional: None,
            },
        ]
    );
}

#[test]
fn a_format_3_native_module_version_that_is_no_version_is_refused() {
    for version in ["\"abc\"", "\"*\""] {
        let text = format_3("", &FORMAT_3_NATIVE.replace("\"2.0\"", version));
        let diagnostics = rejected(&text);
        assert!(
            has(
                &diagnostics,
                Severity::Error,
                "dependencies/0/version",
                |c| matches!(c.id(), "core/dependency_invalid_version"),
            ),
            "{version}: {diagnostics:?}"
        );
    }
}

#[test]
fn a_format_3_native_module_version_written_as_an_array_is_refused() {
    let text = format_3("", &FORMAT_3_NATIVE.replace("\"2.0\"", "[2, 0, 0]"));
    let diagnostics = rejected(&text);
    assert!(
        has(
            &diagnostics,
            Severity::Error,
            "dependencies/0/version",
            |c| matches!(c.id(), "core/invalid_type"),
        ),
        "{diagnostics:?}"
    );
}

#[test]
fn a_format_3_native_module_dependency_with_a_uuid_is_refused() {
    let both = format_3(
        "",
        &FORMAT_3_NATIVE.replace(
            "\"optional\": true",
            "\"uuid\": \"33333333-3333-3333-3333-333333333333\"",
        ),
    );
    assert!(has(
        &rejected(&both),
        Severity::Error,
        "dependencies/0/uuid",
        |c| matches!(c.id(), "core/unrecognized_field")
    ));
}

/// Two native module dependencies of a legacy manifest: an array version, and one with a
/// `uuid` as well.
const LEGACY_NATIVE: &str = r#",
  "dependencies": [
    { "module_name": "@minecraft/server", "version": [2, 0, 0] },
    { "module_name": "@minecraft/server", "uuid": "33333333-3333-3333-3333-333333333333", "version": "2.0.0" }
  ]"#;

#[test]
fn a_legacy_native_module_dependency_with_a_uuid_is_dropped_with_a_warning() {
    let document = loads(&format_2("", LEGACY_NATIVE));
    assert_eq!(document.dependencies.len(), 1);
    assert!(has(
        document.diagnostics(),
        Severity::Warning,
        "dependencies/1",
        |c| matches!(c.id(), "core/invalid_property")
    ));
}

/// A legacy native version must be a full semantic version: `*` and `2.0` are refused.
#[test]
fn a_legacy_native_module_version_that_is_no_full_semver_is_refused() {
    for version in ["\"*\"", "\"2.0\""] {
        let diagnostics = rejected(&format_2("", &LEGACY_NATIVE.replace("[2, 0, 0]", version)));
        assert!(
            has(
                &diagnostics,
                Severity::Error,
                "dependencies/0/version",
                |c| matches!(c.id(), "core/manifest_not_semver")
            ),
            "{version}"
        );
    }
}
