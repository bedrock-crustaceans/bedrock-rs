//! The manifest's version types: `min_engine_version` and `base_game_version`.

use bedrock_addon_core::version::{BaseGameVersion, MinEngineVersion, SemVersion};

use super::common::sem;

#[test]
fn a_min_engine_version_is_built_from_numbers() {
    assert_eq!(
        MinEngineVersion::new(1, 26, 20).version,
        SemVersion::new(1, 26, 20)
    );
}

#[test]
fn format_1_defaults_a_missing_version_to_1_2_5() {
    assert_eq!(
        MinEngineVersion::format_1(None),
        MinEngineVersion::new(1, 2, 5)
    );
    assert_eq!(
        MinEngineVersion::FORMAT_1_DEFAULT,
        MinEngineVersion::new(1, 2, 5)
    );
}

#[test]
fn format_1_caps_1_13_0_and_above_to_1_12_0() {
    assert_eq!(
        MinEngineVersion::format_1(Some(SemVersion::new(1, 13, 0))),
        MinEngineVersion::new(1, 12, 0)
    );
    assert_eq!(
        MinEngineVersion::format_1(Some(SemVersion::new(1, 20, 0))),
        MinEngineVersion::FORMAT_1_CAP
    );
    assert!(MinEngineVersion::new(1, 13, 0).exceeds_format_1_cap());
    assert!(!MinEngineVersion::new(1, 12, 9).exceeds_format_1_cap());
}

#[test]
fn format_1_keeps_a_version_below_the_cap() {
    assert_eq!(
        MinEngineVersion::format_1(Some(SemVersion::new(1, 12, 0))),
        MinEngineVersion::new(1, 12, 0)
    );
    assert_eq!(
        MinEngineVersion::format_1(Some(sem("1.13.0-beta"))).version,
        sem("1.13.0-beta"),
        "a pre-release of 1.13.0 sorts below it"
    );
}

#[test]
fn the_molang_version_of_a_min_engine_version() {
    use bedrock_addon_core::molang::MolangVersion;
    // The Molang version table: [1.20.70, 1.21.100) → 12; ≥ 1.21.100 → 13; 1.2.5 → 0; "*" → 13
    assert_eq!(
        MinEngineVersion::new(1, 21, 0).molang_version(),
        MolangVersion::V12
    );
    assert_eq!(
        MinEngineVersion::new(1, 26, 20).molang_version(),
        MolangVersion::V13
    );
    assert_eq!(
        MinEngineVersion::FORMAT_1_DEFAULT.molang_version(),
        MolangVersion::V0
    );
    assert_eq!(
        MinEngineVersion {
            version: SemVersion::ANY
        }
        .molang_version(),
        MolangVersion::V13
    );
    assert_eq!(
        MinEngineVersion {
            version: sem("1.21.100-beta")
        }
        .molang_version(),
        MolangVersion::V12
    );
}

#[test]
fn a_world_version_includes_the_slices_at_or_below_it() {
    let world = BaseGameVersion::new(SemVersion::new(1, 20, 0));
    assert!(world.includes(&SemVersion::new(1, 19, 0)));
    assert!(world.includes(&SemVersion::new(1, 20, 0)));
    assert!(!world.includes(&SemVersion::new(1, 20, 10)));
}

#[test]
fn the_any_and_the_empty_world_version_include_every_slice() {
    assert!(BaseGameVersion::ANY.is_any());
    assert!(BaseGameVersion::ANY.includes(&SemVersion::new(1, 21, 0)));
    assert_eq!(BaseGameVersion::default(), BaseGameVersion::EMPTY);
    assert!(BaseGameVersion::EMPTY.includes(&SemVersion::new(1, 21, 0)));
    assert!(!BaseGameVersion::INCOMPATIBLE.includes(&SemVersion::new(1, 0, 0)));
}
