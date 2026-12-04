//! The chain of `sounds/sound_definitions.json`: which struct reads which `format_version`.

use bedrock_addon_core::version::SemVersion;
use bedrock_addon_family_sound_definitions_client::history::{self, SoundDefinitionsHistory};

use super::common::{LEGACY, as_written, v};

fn select(major: u16, minor: u16, patch: u16) -> bedrock_addon_core::version::FormatVersion {
    SoundDefinitionsHistory::select(&SemVersion::new(major, minor, patch))
}

#[test]
fn the_chain_is_the_four_structs_in_increasing_order() {
    assert_eq!(
        history::VERSIONS,
        [v(1, 0, 0), v(1, 14, 0), v(1, 20, 20), v(1, 26, 50)]
    );
    assert!(history::VERSIONS.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn a_version_below_1_14_0_is_read_by_the_versionless_struct() {
    assert_eq!(select(0, 0, 0), v(1, 0, 0));
    assert_eq!(select(0, 9, 0), v(1, 0, 0));
    assert_eq!(select(1, 13, 0), v(1, 0, 0));
    assert_eq!(select(1, 13, 999), v(1, 0, 0));
}

#[test]
fn a_version_is_read_by_the_newest_struct_not_above_it() {
    assert_eq!(select(1, 14, 0), v(1, 14, 0));
    assert_eq!(select(1, 20, 19), v(1, 14, 0));
    assert_eq!(select(1, 20, 20), v(1, 20, 20));
    assert_eq!(select(1, 26, 49), v(1, 20, 20));
    assert_eq!(select(1, 26, 50), v(1, 26, 50));
}

#[test]
fn a_version_above_the_chain_is_read_by_the_newest_struct() {
    assert_eq!(select(1, 26, 60), v(1, 26, 50));
    assert_eq!(select(9, 0, 0), v(1, 26, 50));
}

#[test]
fn a_prerelease_of_a_step_s_version_is_read_by_the_struct_before_it() {
    assert_eq!(
        SoundDefinitionsHistory::select(&SemVersion::parse("1.20.20-beta.1").unwrap()),
        v(1, 14, 0)
    );
    assert_eq!(
        SoundDefinitionsHistory::select(&SemVersion::parse("1.26.50-beta.1").unwrap()),
        v(1, 20, 20)
    );
}

#[test]
fn a_file_without_a_version_is_1_13_0_for_the_gates() {
    assert_eq!(as_written(LEGACY).version().effective, v(1, 13, 0));
}

#[test]
fn a_file_is_read_as_written_by_the_struct_of_its_version() {
    use super::common::{DISTANCES, ENVELOPE, LATEST};
    for (text, struct_version, written) in [
        (LEGACY, v(1, 0, 0), None),
        (ENVELOPE, v(1, 14, 0), Some(v(1, 14, 0))),
        (DISTANCES, v(1, 20, 20), Some(v(1, 20, 20))),
        (LATEST, v(1, 26, 50), Some(v(1, 26, 50))),
    ] {
        let any = as_written(text);
        assert_eq!(any.version().parsed_as, struct_version, "{text}");
        assert_eq!(any.value().parsed_version(), struct_version, "{text}");
        assert_eq!(any.version().written, written, "{text}");
    }
}
