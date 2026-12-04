//! Texture sets (`bedrock_addon::families::texture_set`) in a stack: the stack accessor
//! `rp.texture_sets()` and the resolver `rp.resolve_texture` across packs, the capability lints,
//! and the walk that reads no image. One set file read on its own is the family crate's.
//!
//! Each stack fixture is a directory of packs, `pack_a` above `pack_b`, in the family's
//! `tests/fixtures/stack`.

// The crate's one protocol for cost tests, and this binary's one lock.
use bedrock_addon_core::test_cost as cost;

mod common;

use crate::common::responder;

mod rules;

mod stack;

mod walk;

use bedrock_addon::diagnostic::Diagnostic;
use bedrock_addon::document::{Document, Rejected};
use bedrock_addon::families::texture_set::TextureSet;
use bedrock_addon::id::TexturePath;
use bedrock_addon::pack::TextureFile;
use bedrock_addon::pack::{PackStack, Resource};
use common::{Rendered, fixture_stack, rendered};

/// The texture most fixtures are about, and its set.
const STONE: &str = "textures/blocks/stone";
const STONE_SET: &str = "textures/blocks/stone.texture_set.json";

fn stack(name: &str) -> PackStack<Resource> {
    fixture_stack(name)
}

/// What the client loads for `texture` in `stack`.
fn file<'a>(stack: &'a PackStack<Resource>, texture: &str) -> TextureFile<'a> {
    stack
        .resolve_texture(&TexturePath::parse(texture.to_owned()))
        .unwrap_or_else(|| panic!("no pack has {texture}"))
}

/// The texture set that loads for `texture`.
fn set<'a>(stack: &'a PackStack<Resource>, texture: &str) -> &'a Document<TextureSet> {
    let file = file(stack, texture);
    file.set.unwrap_or_else(|| {
        panic!(
            "{texture}: no set loaded: {:#?}",
            file.rejected.map(|r| rendered(r.diagnostics.iter()))
        )
    })
}

/// The rejection of the texture set that wins for `texture`: the client shows the missing
/// texture.
fn missing<'a>(stack: &'a PackStack<Resource>, texture: &str) -> &'a Rejected {
    let file = file(stack, texture);
    assert!(file.is_missing(), "{texture} loads");
    assert!(file.set.is_none() && file.image.is_none());
    file.rejected.unwrap()
}

/// The findings of the rejected set of `texture`.
fn rejected(stack: &PackStack<Resource>, texture: &str) -> Vec<Rendered> {
    rendered(missing(stack, texture).diagnostics.iter())
}

/// Every finding of the texture families of `stack`: atlases, flipbooks, lists, then sets.
fn group(stack: &PackStack<Resource>) -> impl Iterator<Item = &Diagnostic> + '_ {
    stack
        .texture_atlases()
        .diagnostics()
        .chain(stack.flipbooks().diagnostics())
        .chain(stack.texture_lists().diagnostics())
        .chain(stack.texture_sets().diagnostics())
}

/// The findings of the group that are not the capability hint (the fixtures declare no
/// capability; the capability tests of `stack` are about it).
fn findings(stack: &PackStack<Resource>) -> Vec<Rendered> {
    rendered(group(stack).filter(|finding| finding.code.id() != "core/capability_hint"))
}
