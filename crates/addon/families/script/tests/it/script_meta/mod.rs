//! Script-module metadata (`script::meta`): the strict models of the published
//! script metadata (`metadata/`), privileges, type-descriptor lowering, the module catalog and the generated core
//! tables. The `cargo xtask script-meta` generator, its vendoring checks and the comparison of
//! its output with the committed tables are tested where the generator is, in `xtask`
//! (`xtask/src/script_meta/tests/`).
//!
//! The metadata files are Mojang's and never committed: the parse tests use small hand-written
//! documents of the same shapes, and the table tests check what the generator committed. The
//! tests over the real tag are the generator's, in `xtask`; they read
//! `$BEDROCK_ADDON_CORPUS/bedrock-samples` and skip with a message when it is unset.

mod parse;

mod tables;
