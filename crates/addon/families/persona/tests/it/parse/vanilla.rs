//! The 66 meta files of the client's built-in persona pack (`resource_packs/persona/pieces/`,
//! 1.26.60 as shipped, under `tests/fixtures/vanilla/`): the files the game's 1.26.40+ reader
//! loads, so the crate's reader must load every one of them without an error or a warning.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_persona::{ArmSize, Named, Written};

use crate::common::{code_name, vanilla_documents};

#[test]
fn the_client_ships_66_meta_files() {
    assert_eq!(vanilla_documents().len(), 66);
}

#[test]
fn every_vanilla_meta_file_loads_without_an_error_or_a_warning() {
    for (name, _, document) in vanilla_documents() {
        let told: Vec<String> = document
            .diagnostics()
            .iter()
            .filter(|found| found.severity >= Severity::Warning)
            .map(|found| format!("{} {}", code_name(found), found.location.json_path))
            .collect();
        assert!(told.is_empty(), "{name}: {told:?}");
    }
}

#[test]
fn the_empty_arm_size_of_vanilla_is_the_bound_constant() {
    // 116 `arm_size` members, 60 of them `""`.
    let mut sizes = std::collections::BTreeMap::new();
    for (_, _, document) in vanilla_documents() {
        for source in document.value().geometry_sources.iter().flatten() {
            let Some(written) = &source.arm_size else {
                continue;
            };
            assert!(matches!(written, Written::Known(_)), "{written:?}");
            *sizes.entry(written.as_str().to_owned()).or_insert(0) += 1;
        }
    }
    let expected: std::collections::BTreeMap<String, i32> = [("", 60), ("slim", 28), ("wide", 28)]
        .into_iter()
        .map(|(name, count)| (name.to_owned(), count))
        .collect();
    assert_eq!(sizes, expected);
    assert_eq!(ArmSize::from_name("").map(ArmSize::value), Some(3));
}
