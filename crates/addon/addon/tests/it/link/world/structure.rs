//! What a structure names that nothing checks: the entities it holds, which the game copies as
//! they are. The blocks of its palettes are `structure_block`'s; the structures in memory of
//! the tests are built here.

#![allow(unused_imports, reason = "which tests compile depends on the features")]

use bedrock_addon::families::structure::{Palette, Structure};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, StackSet};
use nbtx::{Compound, Value};

use super::super::common::{behavior_pack_of, hosted, leak, stacks_of};
use super::common::tells_no_reference;

pub(super) const HUT: &str = "structures/demo/hut.mcstructure";

/// A palette entry as the game saves one: `{name, states, version}`.
fn entry(name: &str) -> Compound {
    Compound::from_iter([
        ("name".into(), Value::String(name.into())),
        ("states".into(), Value::Compound(Compound::new())),
        ("version".into(), Value::Int(18_168_865)),
    ])
}

/// The bytes of a one-block structure whose palettes are `palettes`: each a name and the
/// names of its blocks.
pub(super) fn structure(palettes: &[(&str, &[&str])]) -> &'static [u8] {
    let mut structure = Structure::new([1, 1, 1]);
    structure.structure.palette = palettes
        .iter()
        .map(|(name, blocks)| {
            let palette = Palette {
                block_palette: blocks.iter().map(|block| entry(block)).collect(),
                ..Palette::default()
            };
            ((*name).to_owned(), palette)
        })
        .collect();
    Box::leak(
        structure
            .to_bytes()
            .expect("a structure encodes")
            .into_boxed_slice(),
    )
}

/// A world with the structure at [`HUT`] and the text files `more`.
pub(super) fn world(
    bytes: &'static [u8],
    more: &[(&'static str, &str)],
    options: LoadOptions,
) -> StackSet {
    let mut files = vec![(HUT, bytes)];
    files.extend(more.iter().map(|(path, text)| (*path, leak(text))));
    let set = stacks_of(vec![behavior_pack_of(1, &files)], Vec::new(), options);
    assert_eq!(set.behavior.structures().iter().count(), 1);
    set
}

/// Without the `block_server` module nobody knows a pack's blocks.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_module_no_palette_block_is_told() {
    let bytes = structure(&[("default", &["demo:lamp"])]);
    let set = world(bytes, &[], hosted(&[]));
    assert!(set.link().is_empty());
}

/// The game copies the entities of a structure as they are.
#[test]
fn the_entities_of_a_structure_are_not_checked() {
    let mut structure = Structure::new([1, 1, 1]);
    structure.structure.entities = vec![Compound::from_iter([(
        "identifier".into(),
        Value::String("demo:no_such_entity".into()),
    )])];
    let bytes: &'static [u8] = Box::leak(
        structure
            .to_bytes()
            .expect("a structure encodes")
            .into_boxed_slice(),
    );
    let pack = behavior_pack_of(1, &[("structures/demo/hut.mcstructure", bytes)]);
    let set: StackSet = stacks_of(vec![pack], Vec::new(), LoadOptions::default());
    let structures = set.behavior.structures();
    assert_eq!(structures.iter().count(), 1);
    assert_eq!(
        structures
            .iter()
            .map(|(_, document)| document.value().structure.entities.len())
            .sum::<usize>(),
        1
    );
    tells_no_reference(structures.diagnostics(), &set.link());
}
