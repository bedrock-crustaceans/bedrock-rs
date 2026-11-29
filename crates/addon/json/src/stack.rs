//! The stack of the recursive walks.
//!
//! The parse is iterative, but three walks of the crate family go by a call for each level of
//! the type, and for each level of the text where the type holds itself or an untyped member:
//! the typed read (`FromJson`, whose derived impls call one another down the type), the walk
//! for null members and the writer ([`Writer::write`](crate::Writer::write)). In a debug build
//! a level takes tens of kilobytes, an optimised build a fraction of that, so a text within
//! [`MAX_JSON_DEPTH`](crate::MAX_JSON_DEPTH) could take more than a megabyte, and more than the
//! eight of a main thread where the type is unkind. A stack that overflows is no error a caller
//! can handle: the process ends. What a level takes is measured by the margin test of
//! the crate that owns the typed read, which runs each walk in a child process on half of what
//! [`to_stay`] asks a thread to have left, for the costliest shapes (a struct that holds itself
//! in a list, a map or a box, an untagged enum), and by its `tests/json_stack.rs`, which reads
//! documents at the depth limit on a thread with a megabyte.
//!
//! So a walk asks how deep the text nests, which a parse knows before the read starts, and
//! gives itself the stack that depth can take. Two sizes, both by the depth:
//!
//! - what the thread must have left for the walk to run where it is ([`to_stay`]): two to
//!   three times what the costliest type of the crates takes, in the build at hand;
//! - the stack made for the walk where the thread has less ([`made`]): several times that
//!   again, since it costs address space and nothing else. It is mapped for the walk with a
//!   guard page below it and unmapped after, on the same thread (no value crosses a thread,
//!   so no target need be `Send`).
//!
//! What stays outside the rule:
//!
//! - WebAssembly, where a module has the one stack it was linked with;
//! - a target on which `stacker` has no way to give a call another stack: it then runs the
//!   walk where it is, without a word;
//! - a host that cannot map the stack (an address-space limit, strict overcommit, a 32-bit
//!   address space that is full): `stacker` panics there. The stack made for a text at the
//!   limit is 65 MiB of address space; pages are taken as they are touched.

/// Whether the crate is built without optimisation, as far as it can tell: with debug
/// assertions (the `dev` and `test` profiles), or at `opt-level` 0 (`build.rs`). The walks
/// this sizes are built by the same profile unless a package override says otherwise; an
/// override that leaves them unoptimised below an optimised crate is the one case this
/// misjudges, and there the stack to stay on is below what the costliest type of the crates
/// takes at the limit: such a build is short on a thread that has between the two left. No
/// profile of the workspace is one.
const UNOPTIMISED: bool = cfg!(debug_assertions) || cfg!(unoptimised);

/// The stack made for one level of a text: several times what the costliest shape of the
/// margin test takes in a debug build (an untagged enum, a box and a struct).
const MADE_A_LEVEL: usize = 512 * 1024;

/// The stack made for a walk whatever the text: the levels a type has of its own above the
/// first array or object, and what a conversion at a leaf runs (a Molang expression is
/// compiled there, some 384 KiB unoptimised).
const MADE_FOR_A_READ: usize = 1024 * 1024;

/// What a thread must have left for one level of a text if the walk is to stay on it.
/// Twice what the costliest type of the crates takes, and more than that for the costliest
/// shape there is, in each build (the margin test checks each walk on half of it).
const TO_STAY_A_LEVEL: usize = if UNOPTIMISED { 128 * 1024 } else { 32 * 1024 };

/// What a thread must have left for a walk whatever the text, if the walk is to stay on it.
const TO_STAY_FOR_A_READ: usize = if UNOPTIMISED { 1024 * 1024 } else { 512 * 1024 };

/// The stack made for a walk of a text or value that nests `levels` deep.
pub const fn made(levels: usize) -> usize {
    MADE_FOR_A_READ.saturating_add(levels.saturating_mul(MADE_A_LEVEL))
}

/// The stack a thread must have left for a walk of a text or value that nests `levels` deep
/// to run on it.
pub const fn to_stay(levels: usize) -> usize {
    TO_STAY_FOR_A_READ.saturating_add(levels.saturating_mul(TO_STAY_A_LEVEL))
}

/// Runs `walk`, the typed read of a text that nests `levels` deep (or a walk of a value that
/// deep), with the stack it may take: on the thread's own where [`to_stay`] of it is left,
/// else on one of [`made`] bytes.
#[cfg(not(target_family = "wasm"))]
pub fn with_stack_for<R>(levels: usize, walk: impl FnOnce() -> R) -> R {
    stacker::maybe_grow(to_stay(levels), made(levels), walk)
}

/// Runs `walk` on the stack there is. A WebAssembly module has one stack, sized when the
/// module is linked, and no other can be made with a guard below it: the embedder sizes it
/// (`MAX_JSON_DEPTH`).
#[cfg(target_family = "wasm")]
pub fn with_stack_for<R>(levels: usize, walk: impl FnOnce() -> R) -> R {
    let _ = (to_stay(levels), made(levels));
    walk()
}

#[cfg(test)]
mod tests {
    use super::{made, to_stay};

    /// The stack made is never the smaller of the two.
    #[test]
    fn the_stack_made_is_larger_than_the_stack_to_stay_on() {
        for levels in [0, 1, 16, 128, 100_000] {
            assert!(made(levels) >= to_stay(levels));
        }
    }
}
