//! The 22 tree files of vanilla's behaviour pack, each read alone (see the fixture's
//! `source.txt`).

use bedrock_addon_family_behavior_tree::Node;

use super::super::common::*;

const VANILLA: &str = "vanilla_1_26_45";

/// The file names of the vanilla fixture's trees, sorted.
fn vanilla_files() -> Vec<String> {
    let folder = fixtures().join(VANILLA).join("pack/behavior_trees");
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn every_vanilla_file_loads_without_a_finding() {
    let files = vanilla_files();
    assert_eq!(files.len(), 22);
    for file in files {
        let tree = parse_fixture(VANILLA, &file)
            .unwrap_or_else(|rejected| panic!("{file}: {:#?}", rejected.diagnostics));
        assert!(
            tree.diagnostics().is_empty(),
            "{file}: {:#?}",
            tree.diagnostics()
        );
    }
}

#[test]
fn a_vanilla_tree_s_members_are_read() {
    let (Node::Sequence { children, .. }, _) = &fixture_root(VANILLA, "collect_items.json") else {
        panic!()
    };
    let Some(
        [
            _,
            Node::MoveTo {
                pos,
                distance_epsilon,
                ..
            },
            _,
        ],
    ) = children.as_deref()
    else {
        panic!("{children:?}")
    };
    assert_eq!(pos, &param([0.0, 0.0, 0.0], "target_pos"));
    assert_eq!(distance_epsilon, &param(1.5, ""));
}

/// The raw text is the file, byte for byte: vanilla's files have CRLF line ends.
#[test]
fn a_vanilla_tree_s_raw_text_is_its_file() {
    let collect = loaded_fixture(VANILLA, "collect_items.json");
    assert_eq!(
        collect.raw,
        fixture_text("vanilla_1_26_45/pack/behavior_trees/collect_items.json")
    );
    assert!(collect.raw.contains("\r\n"));
}
