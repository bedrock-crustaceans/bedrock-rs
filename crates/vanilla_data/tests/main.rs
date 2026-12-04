//! The one test binary of this crate. Every file of `tests/` is a module here: a test binary
//! each cost a link and a copy of every dependency on disk.
//!
//! A new test file needs its `mod` line below; `every_test_file_is_a_module` fails without it.

#![allow(
    clippy::duplicate_mod,
    reason = "the files a few suites share stay `#[path]` modules of each suite"
)]

#[path = "air_query.rs"]
mod air_query;
#[path = "biome_provider.rs"]
mod biome_provider;
#[path = "content_provider.rs"]
mod content_provider;
#[path = "cross_version_upgrade.rs"]
mod cross_version_upgrade;
#[path = "generated_palette_provider.rs"]
mod generated_palette_provider;
#[path = "test.rs"]
mod test;

#[test]
fn every_test_file_is_a_module() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let main = include_str!("main.rs");
    for entry in std::fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if let Some(stem) = name.strip_suffix(".rs")
            && stem != "main"
        {
            assert!(
                main.lines().any(|line| line == format!("mod {stem};")),
                "tests/{name} is not a module of tests/main.rs"
            );
        }
    }
}
