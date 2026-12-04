//! The game's fog files outside the repository (`BEDROCK_ADDON_CORPUS`); without them the
//! tests print that they skipped.

use bedrock_addon_test_support::corpus;

use crate::common::{V1_16_100, as_written, assert_upgrades_by_identity, base_game, loaded};

/// Each `fogs/*.json` at 1.16.100 that the corpus has in the game's sample packs and in the
/// packs of the retail build is an identity through the upgrade.
#[test]
fn every_vanilla_fog_of_1_16_100_in_the_corpus_upgrades_by_identity() {
    let Some(corpus) = std::env::var_os("BEDROCK_ADDON_CORPUS") else {
        corpus::skipped(
            "the vanilla fog files at 1.16.100",
            corpus::not_set(corpus::CORPUS),
        );
        return;
    };
    let corpus = std::path::PathBuf::from(corpus);
    let mut folders = vec![corpus.join("bedrock-samples/resource_pack/fogs")];
    let mut packs: Vec<_> = std::fs::read_dir(corpus.join("gdk-retail/resource_packs"))
        .map_or_default(|packs| {
            packs
                .map(|pack| pack.unwrap().path().join("fogs"))
                .collect()
        });
    packs.sort();
    folders.extend(packs);
    let (mut checked, mut newer) = (0, 0);
    for folder in folders.iter().filter(|folder| folder.is_dir()) {
        let mut files: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .map(|file| file.unwrap().path())
            .filter(|file| file.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        for file in files {
            let name = file.display().to_string();
            let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{name}: {e}"));
            if loaded(as_written(&text, &base_game())).parsed_version() == V1_16_100 {
                assert_upgrades_by_identity(&name, &text);
                checked += 1;
            } else {
                newer += 1;
            }
        }
    }
    eprintln!("{checked} vanilla fog files at 1.16.100 are identities; {newer} of a later format");
    // The folder counts 30 in the 1.16.100 pack alone.
    assert!(checked >= 30, "{checked} files at 1.16.100");
}
