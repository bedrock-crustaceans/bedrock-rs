//! What every rule of scripting shares: it is a rule of the load. The stack's `scripts()`
//! collection tells each finding once, none of them is of the link phase, and
//! `StackSet::link()` adds nothing about a manifest or a script file. Held over every world of
//! the script tests.

use bedrock_addon::diagnostic::Phase;
use bedrock_addon::pack::{LinkOptions, StackSet};

use super::common::about_scripts;

/// Every world of the script tests.
fn every_world() -> Vec<StackSet> {
    #[allow(unused_mut, reason = "the configuration's world is the feature's")]
    let mut worlds = super::manifest::worlds();
    worlds.extend(super::imports::worlds());
    #[cfg(feature = "server_config")]
    worlds.push(super::server_config::requesting_server_ui());
    worlds
}

#[test]
fn the_load_report_holds_each_finding_of_a_script_bundle_once() {
    for set in every_world() {
        let report = set.load_all();
        for finding in set.behavior.scripts()[0].findings() {
            let copies = report.iter().filter(|other| *other == finding).count();
            assert_eq!(copies, 1, "{finding}");
        }
    }
}

#[test]
fn no_finding_of_a_script_bundle_is_of_the_link_phase() {
    for set in every_world() {
        for finding in set.behavior.scripts()[0].findings() {
            assert_ne!(finding.phase, Phase::Link, "{finding}");
        }
    }
}

#[test]
fn the_pass_tells_nothing_of_a_manifest_or_a_script_file_with_or_without_the_lints() {
    for set in every_world() {
        for lints in [true, false] {
            let options = LinkOptions {
                lints,
                ..Default::default()
            };
            assert_eq!(about_scripts(&set, options), [], "lints: {lints}");
        }
    }
}
