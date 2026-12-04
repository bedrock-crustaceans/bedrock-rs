//! Structures through a behaviour stack: which files the walk reads and reports
//! (`walk.rs`), and which copy a lookup by identifier finds (`lookup.rs`).

mod lookup;
mod walk;

use bedrock_addon::families::structure::Structure;
use bedrock_addon::id::StructureId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, Pack, PackStack};

use crate::structure::common::{BODY, bytes, fixture};

/// A fixture's bytes, leaked: `Spec::file` takes `'static` bytes.
fn leaked(name: &str) -> &'static [u8] {
    Box::leak(fixture(name).into_boxed_slice())
}

/// A valid structure (`vanilla_1x1x1`).
fn valid() -> &'static [u8] {
    leaked("vanilla_1x1x1")
}

/// A file that fails to load (`format_version_2`).
fn broken() -> &'static [u8] {
    leaked("format_version_2")
}

/// A valid structure whose world origin's x tells the copies apart.
fn marked(x: i32) -> &'static [u8] {
    let text = format!(
        "{{format_version: 1, size: [1, 1, 1], structure_world_origin: [{x}, 0, 0], structure: {{{BODY}}}}}"
    );
    Box::leak(bytes(&text).into_boxed_slice())
}

/// A stack of `packs`, top first.
fn stack_of(packs: impl IntoIterator<Item = Pack>) -> PackStack<Behavior> {
    PackStack::<Behavior>::of(packs, LoadOptions::default()).expect("a behaviour stack")
}

fn id(text: &str) -> StructureId {
    StructureId::parse(text)
}

/// The world origin's x of the structure `find` gives for `text`.
fn found(stack: &PackStack<Behavior>, text: &str) -> Option<i32> {
    found_in(stack, text).map(|(x, _)| x)
}

/// The world origin's x of the structure `find` gives for `text`, with its file.
fn found_in(stack: &PackStack<Behavior>, text: &str) -> Option<(i32, String)> {
    Structure::find(stack.structures(), &id(text))
        .expect("namespaced")
        .map(|d| (d.structure_world_origin[0], d.origin().path.to_string()))
}

/// A valid structure at x 2 whose one index is outside its empty `default` palette, which
/// loads with one information finding.
fn one_index_outside_its_palette() -> &'static [u8] {
    let text = "{format_version: 1, size: [1, 1, 1], structure_world_origin: [2, 0, 0], structure: {block_indices: [[5], [-1]], entities: [], palette: {default: {block_palette: [], block_position_data: {}}}}}";
    Box::leak(bytes(text).into_boxed_slice())
}
