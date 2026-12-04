//! The one test binary of this crate. Every file of `tests/` is a module here: a test binary
//! each cost a link and a copy of every dependency on disk.
//!
//! A new test file needs its `mod` line below; `every_test_file_is_a_module` fails without it.

#![allow(
    clippy::duplicate_mod,
    reason = "the files a few suites share stay `#[path]` modules of each suite"
)]

#[path = "block_descriptor.rs"]
mod block_descriptor;
#[path = "color.rs"]
mod color;
#[path = "event.rs"]
mod event;
#[path = "family_rows.rs"]
mod family_rows;
#[path = "findings.rs"]
mod findings;
#[path = "flag.rs"]
mod flag;
#[path = "item_descriptor.rs"]
mod item_descriptor;
#[path = "keyframes.rs"]
mod keyframes;
#[path = "menu_category.rs"]
mod menu_category;
#[path = "one_or_many.rs"]
mod one_or_many;
#[path = "schema_holder.rs"]
mod schema_holder;
#[path = "vec.rs"]
mod vec;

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
