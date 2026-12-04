//! An attachable in a stack: which definition of an identifier a stack ends up with, the item
//! bindings it gathers, and which files of a pack are attachables. Packs are listed highest
//! priority first; every manifest is at 1.21.0 unless a test says otherwise.

mod bindings;

mod definitions;

mod placement;
