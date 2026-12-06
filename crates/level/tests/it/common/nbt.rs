//! Shared NBT generators for the property tests: primitive-typed leaves, and bounded-depth
//! compounds and lists built on them.

use proptest::prelude::*;

/// One primitive-typed NBT value: `Byte`, `Short`, `Int`, `Long`, `Float`,
/// or a short printable `String`. Deliberately excludes `Double`,
/// `ByteArray`/`IntArray`/`LongArray`, `List`, and `Compound` -- callers
/// that need nested or list-shaped content build that themselves on top of
/// this leaf, the same way both original call sites did.
pub fn nbt_leaf() -> impl Strategy<Value = nbtx::Value> {
    prop_oneof![
        any::<i8>().prop_map(nbtx::Value::Byte),
        any::<i16>().prop_map(nbtx::Value::Short),
        any::<i32>().prop_map(nbtx::Value::Int),
        any::<i64>().prop_map(nbtx::Value::Long),
        any::<f32>().prop_map(nbtx::Value::Float),
        "[a-zA-Z0-9 ]{0,16}".prop_map(|s| nbtx::Value::String(s.into())),
    ]
}

/// A small, depth-bounded NBT value: `nbt_leaf()` primitives, plus one level
/// of `Compound` and homogeneous `List` nesting. Enough to exercise
/// order-preserving compound re-encoding and list-of-compound content
/// (the actual shape both actor records and tick entries use) without a
/// full unbounded recursive generator.
fn nbt_compound(depth: u32) -> impl Strategy<Value = nbtx::Value> {
    let field_name = "[A-Za-z]{1,10}";
    if depth == 0 {
        proptest::collection::vec((field_name, nbt_leaf()), 0..5)
            .prop_map(|fields| {
                let mut c = nbtx::Compound::new();
                for (name, value) in fields {
                    c.insert(name.into(), value);
                }
                nbtx::Value::Compound(c)
            })
            .boxed()
    } else {
        proptest::collection::vec((field_name, nbt_value(depth - 1)), 0..4)
            .prop_map(|fields| {
                let mut c = nbtx::Compound::new();
                for (name, value) in fields {
                    c.insert(name.into(), value);
                }
                nbtx::Value::Compound(c)
            })
            .boxed()
    }
}

/// A homogeneous `List` -- every real NBT list carries one element type, and
/// `nbtx` derives the on-disk element tag from the first element, so a
/// mixed-type list would not round-trip through this crate's own encoder
/// either; the generator only ever produces homogeneous ones.
fn nbt_list(depth: u32) -> impl Strategy<Value = nbtx::Value> {
    nbt_leaf_or_compound(depth)
        .prop_flat_map(|sample| {
            let strat = match sample {
                nbtx::Value::Byte(_) => any::<i8>().prop_map(nbtx::Value::Byte).boxed(),
                nbtx::Value::Short(_) => any::<i16>().prop_map(nbtx::Value::Short).boxed(),
                nbtx::Value::Int(_) => any::<i32>().prop_map(nbtx::Value::Int).boxed(),
                nbtx::Value::Long(_) => any::<i64>().prop_map(nbtx::Value::Long).boxed(),
                nbtx::Value::Float(_) => any::<f32>().prop_map(nbtx::Value::Float).boxed(),
                nbtx::Value::String(_) => "[a-zA-Z0-9]{0,10}"
                    .prop_map(|s| nbtx::Value::String(s.into()))
                    .boxed(),
                _ => Just(sample.clone()).boxed(),
            };
            proptest::collection::vec(strat, 0..4)
        })
        .prop_map(|values| {
            nbtx::Value::List(nbtx::ValueList::try_from(values).expect("a homogeneous list"))
        })
}

fn nbt_leaf_or_compound(depth: u32) -> impl Strategy<Value = nbtx::Value> {
    if depth == 0 {
        nbt_leaf().boxed()
    } else {
        prop_oneof![nbt_leaf(), nbt_compound(depth - 1)].boxed()
    }
}

fn nbt_value(depth: u32) -> impl Strategy<Value = nbtx::Value> {
    if depth == 0 {
        nbt_leaf().boxed()
    } else {
        prop_oneof![
            2 => nbt_leaf(),
            1 => nbt_compound(depth - 1),
            1 => nbt_list(depth - 1),
        ]
        .boxed()
    }
}

/// A top-level record value is always a `Compound` -- the root tag every
/// real actor/tick record uses.
pub fn nbt_compound_root() -> impl Strategy<Value = nbtx::Value> {
    nbt_compound(2)
}
