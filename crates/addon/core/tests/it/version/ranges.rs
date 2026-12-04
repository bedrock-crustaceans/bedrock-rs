//! `VersionRange` containment under the four range models over three struct versions.

use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersionInput, VersionRange};

use super::common::fv;

fn input(text: &str) -> FormatVersionInput {
    FormatVersionInput::parse(text).unwrap()
}

#[test]
fn a_right_open_range_excludes_its_end_and_takes_the_end_prerelease() {
    let range = VersionRange::right_open(fv(1, 20, 0), fv(1, 21, 60));
    assert!(range.contains(fv(1, 20, 0)));
    assert!(range.contains(fv(1, 21, 50)));
    assert!(!range.contains(fv(1, 21, 60)));
    assert!(!range.contains(fv(1, 19, 0)));
    // `1.21.60-beta.3` sorts below 1.21.60, so it selects the struct below
    assert!(range.contains_input(&input("1.21.60-beta.3")));
    assert!(!range.contains_input(&input("1.20.0-beta.1")));
}

#[test]
fn a_closed_range_includes_both_ends() {
    let range = VersionRange::closed(fv(1, 21, 60), ENGINE_VERSION);
    assert!(range.contains(fv(1, 21, 60)));
    assert!(range.contains(ENGINE_VERSION));
    assert!(!range.contains(fv(1, 26, 61)));
    assert!(range.contains_input(&input("1.26.60-beta.1")));
    assert!(
        !range.contains_input(&input("1.21.60-beta.1")),
        "FLOOR-beta.n is uncovered"
    );
}

#[test]
fn an_exact_range_takes_only_its_version() {
    let range = VersionRange::exact(fv(1, 21, 30));
    assert!(range.contains(fv(1, 21, 30)));
    assert!(!range.contains(fv(1, 21, 31)));
    assert!(!range.contains(fv(1, 21, 29)));
    assert!(!range.contains_input(&input("1.21.30-beta.1")));
    assert!(range.contains_input(&input("1.21.30")));
}

#[test]
fn the_beta_literal_is_in_no_range() {
    let range = VersionRange::closed(fv(0, 0, 0), fv(u16::MAX, u16::MAX, u16::MAX));
    assert!(!range.contains_input(&input("beta")));
}

#[test]
fn a_half_open_to_engine_chain_has_no_struct_for_the_engine_version() {
    let chain = [
        VersionRange::right_open(fv(1, 21, 60), fv(1, 26, 0)),
        VersionRange::right_open(fv(1, 26, 0), ENGINE_VERSION),
    ];
    assert!(chain.iter().any(|r| r.contains(fv(1, 26, 49))));
    assert!(!chain.iter().any(|r| r.contains(ENGINE_VERSION)));
}

#[test]
fn a_range_shows_its_bounds() {
    assert_eq!(
        VersionRange::right_open(fv(1, 20, 0), fv(1, 21, 60)).to_string(),
        "[1.20.0, 1.21.60)"
    );
    assert_eq!(
        VersionRange::exact(fv(1, 21, 30)).to_string(),
        "[1.21.30, 1.21.30]"
    );
}
