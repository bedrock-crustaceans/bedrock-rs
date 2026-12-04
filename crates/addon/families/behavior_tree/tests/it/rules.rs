//! Every finding of a file read alone carries the file's pack and path, at a member or at a
//! text that is no JSON.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_family_behavior_tree::BehaviorTree;
use bedrock_addon_test_support::{assert_located, read_alone};

const PATH: &str = "behavior_trees/test.json";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<BehaviorTree>(PATH, text)
}

/// A tree that loads with an unknown key in a node's body: the key's information is placed in
/// the file.
#[test]
fn an_unknown_member_s_finding_carries_the_file_and_pack() {
    let (loaded, findings) = read(
        r#"{"minecraft:behavior_tree": {"minecraft:name": "t", "minecraft:root": {"minecraft:wait": {"extra": 1}}}}"#,
    );
    assert!(loaded);
    let codes: Vec<&str> = findings.iter().map(|d| d.code.id()).collect();
    assert_eq!(codes, ["core/unrecognized_field"]);
    assert_located(&findings, PATH);
}

#[test]
fn a_rejection_s_findings_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}
