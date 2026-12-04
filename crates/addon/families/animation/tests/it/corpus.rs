//! The game's animation files outside the repository (`BEDROCK_ADDON_CORPUS`); without them the
//! tests print that they skipped.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_test_support::corpus;

use crate::common::{animation, lines, rp};

/// Every animation of the game's resource pack (143 files) reads without an error.
#[test]
fn every_vanilla_resource_pack_animation_loads_without_an_error() {
    let Some(corpus) = std::env::var_os("BEDROCK_ADDON_CORPUS") else {
        corpus::skipped(
            "the vanilla resource-pack animations",
            corpus::not_set(corpus::CORPUS),
        );
        return;
    };
    let dir = std::path::PathBuf::from(corpus).join("bedrock-samples/resource_pack/animations");
    let cx = rp(1, 21, 0);
    let mut count = 0;
    let mut errors = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        count += 1;
        match animation(&text, &cx) {
            Ok(document) => errors.extend(
                document
                    .diagnostics()
                    .at_least(Severity::Error)
                    .map(|d| format!("{}: {d}", path.display())),
            ),
            Err(rejected) => errors.push(format!(
                "{}: {}",
                path.display(),
                lines(&rejected.diagnostics).join("; ")
            )),
        }
    }
    assert_eq!(count, 143);
    assert!(errors.is_empty(), "{errors:#?}");
}
