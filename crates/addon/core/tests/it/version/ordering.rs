//! The order of `SemVersion`s: numeric, a pre-release below its release, build metadata ignored,
//! the any version and the beta literal at the top.

use bedrock_addon_core::version::{ENGINE_VERSION, SemVersion};
use std::cmp::Ordering;

use super::common::{hash_of, sem};

#[test]
fn numbers_compare_numerically() {
    assert!(sem("1.9.0") < sem("1.10.0"));
    assert!(sem("1.21.60") < sem("1.21.100"));
    assert!(sem("2.0.0") > sem("1.99.99"));
}

#[test]
fn a_pre_release_sorts_below_its_release() {
    assert!(sem("1.21.60-beta.3") < sem("1.21.60"));
    assert!(sem("1.21.60-beta.3") > sem("1.21.50"));
}

#[test]
fn a_pre_release_list_that_is_a_prefix_sorts_lower() {
    assert!(sem("1.0.0-alpha") < sem("1.0.0-alpha.1"));
    assert!(sem("1.0.0-alpha.1") < sem("1.0.0-alpha.beta"));
    assert!(sem("1.0.0-beta.2") < sem("1.0.0-beta.11"));
}

#[test]
fn build_metadata_takes_no_part() {
    assert_eq!(sem("1.2.3+a"), sem("1.2.3+b"));
    assert_eq!(hash_of(&sem("1.2.3+a")), hash_of(&sem("1.2.3")));
    assert_eq!(sem("1.2.3+a").cmp(&sem("1.2.3")), Ordering::Equal);
}

#[test]
fn the_any_version_is_the_maximum_and_equal_only_to_itself() {
    assert!(SemVersion::ANY > sem("65535.65535.65535"));
    assert!(SemVersion::ANY > sem("beta"));
    assert_eq!(SemVersion::ANY, sem("*"));
    assert_ne!(SemVersion::ANY, SemVersion::new(0, 0, 0));
    assert_eq!(SemVersion::ANY.cmp(&SemVersion::ANY), Ordering::Equal);
}

#[test]
fn the_beta_literal_sorts_above_every_released_engine() {
    assert!(sem("beta") > SemVersion::from(ENGINE_VERSION));
}

/// Equal versions hash alike: build metadata takes no part. Leading zeros do not
/// parse, so `beta.01` and `beta.1` are not a pair.
#[test]
fn equal_versions_hash_equally() {
    let pairs = [
        ("1.0.0-beta.1", "1.0.0-beta.1+x"),
        ("1.0.0-rc.7.x", "1.0.0-rc.7.x"),
        ("1.2.3+a", "1.2.3+b"),
        ("*", "*"),
    ];
    for (a, b) in pairs {
        assert_eq!(sem(a), sem(b), "{a} == {b}");
        assert_eq!(hash_of(&sem(a)), hash_of(&sem(b)), "{a} and {b} hash alike");
    }
    assert_ne!(sem("1.0.0-beta.1"), sem("1.0.0-beta.1a"));
}

/// `satisfies(other)` holds when the major is equal and the minor is at least `other`'s.
#[test]
fn satisfies_needs_the_same_major_and_at_least_the_minor() {
    assert!(sem("1.2.0").satisfies(&sem("1.2.0")));
    assert!(sem("1.3.0").satisfies(&sem("1.2.5")));
    assert!(sem("1.2.0").satisfies(&sem("1.2.9")), "patch takes no part");
    assert!(!sem("1.1.9").satisfies(&sem("1.2.0")));
    assert!(!sem("2.2.0").satisfies(&sem("1.2.0")));
}
