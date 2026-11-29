//! The descriptors of the types `ToJson` is implemented for in this crate: scalars, strings,
//! options, sequences, maps, pointers and the untyped `Value`.

use std::any::TypeId;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use indexmap::{IndexMap, IndexSet};

use super::{Described, Descriptor, Kind, Scalar, Special, descriptor_of};
use crate::Value;

/// A scalar's descriptor, named for its type.
macro_rules! scalars {
    ($($t:ty => $scalar:ident),* $(,)?) => {$(
        impl Described for $t {
            const DESCRIPTOR: &'static Descriptor = &Descriptor {
                name: stringify!($t),
                type_id: TypeId::of::<Self>,
                kind: Kind::Scalar(Scalar::$scalar),
                ..Descriptor::EMPTY
            };
        }
    )*};
}

scalars!(
    () => Unit, bool => Bool, char => Char, str => String,
    u8 => U8, u16 => U16, u32 => U32, u64 => U64, u128 => U128, usize => Usize,
    i8 => I8, i16 => I16, i32 => I32, i64 => I64, i128 => I128, isize => Isize,
    f32 => F32, f64 => F64,
);

/// A string type's descriptor, by its path.
macro_rules! strings {
    ($($t:ty => $name:literal),* $(,)?) => {$(
        impl Described for $t {
            const DESCRIPTOR: &'static Descriptor = &Descriptor {
                name: $name,
                type_id: TypeId::of::<Self>,
                kind: Kind::Scalar(Scalar::String),
                ..Descriptor::EMPTY
            };
        }
    )*};
}

strings!(
    String => "alloc::string::String",
    Path => "std::path::Path",
    PathBuf => "std::path::PathBuf",
    uuid::Uuid => "uuid::Uuid",
);

impl Described for Value {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_json::Value",
        type_id: TypeId::of::<Self>,
        kind: Kind::Value,
        special: Some(Special::Value),
        ..Descriptor::EMPTY
    };
}

impl Described for bytes::Bytes {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bytes::Bytes",
        type_id: TypeId::of::<Self>,
        kind: Kind::List(descriptor_of::<u8>),
        ..Descriptor::EMPTY
    };
}

impl<T: Described> Described for Option<T> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "core::option::Option",
        type_id: TypeId::of::<Self>,
        kind: Kind::Option(descriptor_of::<T>),
        ..Descriptor::EMPTY
    };
}

impl<T: Described> Described for [T] {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "[T]",
        type_id: TypeId::of::<Self>,
        kind: Kind::List(descriptor_of::<T>),
        ..Descriptor::EMPTY
    };
}

impl<T: Described> Described for Vec<T> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "alloc::vec::Vec",
        type_id: TypeId::of::<Self>,
        kind: Kind::List(descriptor_of::<T>),
        ..Descriptor::EMPTY
    };
}

impl<T: Described, const N: usize> Described for [T; N] {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "[T; N]",
        type_id: TypeId::of::<Self>,
        kind: Kind::Array {
            element: descriptor_of::<T>,
            len: N,
        },
        ..Descriptor::EMPTY
    };
}

impl<T: Described, S: 'static> Described for IndexSet<T, S> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "indexmap::IndexSet",
        type_id: TypeId::of::<Self>,
        kind: Kind::Set(descriptor_of::<T>),
        ..Descriptor::EMPTY
    };
}

impl<T: Described> Described for BTreeSet<T> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "alloc::collections::BTreeSet",
        type_id: TypeId::of::<Self>,
        kind: Kind::Set(descriptor_of::<T>),
        ..Descriptor::EMPTY
    };
}

impl<K: Described, V: Described, S: 'static> Described for IndexMap<K, V, S> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "indexmap::IndexMap",
        type_id: TypeId::of::<Self>,
        kind: Kind::Map {
            key: descriptor_of::<K>,
            value: descriptor_of::<V>,
        },
        ..Descriptor::EMPTY
    };
}

impl<K: Described, V: Described> Described for BTreeMap<K, V> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "alloc::collections::BTreeMap",
        type_id: TypeId::of::<Self>,
        kind: Kind::Map {
            key: descriptor_of::<K>,
            value: descriptor_of::<V>,
        },
        ..Descriptor::EMPTY
    };
}

impl<T: Described + ?Sized> Described for Box<T> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "alloc::boxed::Box",
        type_id: TypeId::of::<Self>,
        kind: Kind::Pointer(descriptor_of::<T>),
        ..Descriptor::EMPTY
    };
}

impl<T: Described + ?Sized> Described for Arc<T> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "alloc::sync::Arc",
        type_id: TypeId::of::<Self>,
        kind: Kind::Pointer(descriptor_of::<T>),
        ..Descriptor::EMPTY
    };
}

impl<B: Described + ToOwned + ?Sized> Described for Cow<'static, B> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "alloc::borrow::Cow",
        type_id: TypeId::of::<Self>,
        kind: Kind::Pointer(descriptor_of::<B>),
        ..Descriptor::EMPTY
    };
}

/// A tuple's descriptor: an array of its fields' types.
macro_rules! tuples {
    ($(($($t:ident),+))*) => {$(
        impl<$($t: Described),+> Described for ($($t,)+) {
            const DESCRIPTOR: &'static Descriptor = &Descriptor {
                name: "(..)",
                type_id: TypeId::of::<Self>,
                kind: Kind::Tuple(&[$(descriptor_of::<$t>),+]),
                ..Descriptor::EMPTY
            };
        }
    )*};
}

tuples! {
    (A)
    (A, B)
    (A, B, C)
    (A, B, C, D)
    (A, B, C, D, E)
    (A, B, C, D, E, F)
    (A, B, C, D, E, F, G)
    (A, B, C, D, E, F, G, H)
    (A, B, C, D, E, F, G, H, I)
    (A, B, C, D, E, F, G, H, I, J)
    (A, B, C, D, E, F, G, H, I, J, K)
    (A, B, C, D, E, F, G, H, I, J, K, L)
}
