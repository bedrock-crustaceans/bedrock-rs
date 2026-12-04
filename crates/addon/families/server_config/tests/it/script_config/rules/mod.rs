//! The findings of reading the `config/` folder: every fixture row against its
//! `expected.toml`, then by the file a finding is about.

mod commands;
mod folders;
mod json;
mod net;
mod permissions;
mod secrets;

use crate::script_config::common::{config, expected, fixture, rows, seen};

#[test]
fn each_config_fixture_gives_the_findings_its_expected_toml_lists() {
    for name in rows() {
        let config = config(&name);
        assert_eq!(
            seen(config.diagnostics()),
            expected(&fixture(&name), &["parse"]),
            "{name}: the findings differ from expected.toml"
        );
    }
}
