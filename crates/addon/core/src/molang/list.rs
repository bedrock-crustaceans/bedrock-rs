//! [`MolangList`] as JSON: its writer and its descriptor. The read is its `FromJson` leaf.

use std::any::TypeId;

use bedrock_addon_json::descriptor::Special;
use bedrock_addon_json::{Described, Descriptor, EncodeError, ToJson, Writer};

use super::{Molang, MolangList};

/// One value as [`Molang`] writes it (a constant as its token, a bool as a bool, refused where
/// the writing says so), an array of lists as an array. A list never reads the object form,
/// so an expression is written as its text.
impl ToJson for MolangList {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        match self {
            Self::One(Molang::Expr(source)) => w.str(source.as_str()),
            Self::One(value) => value.write_to(w),
            Self::Many(elements) => {
                w.begin_array()?;
                for element in elements {
                    w.write(element)?;
                }
                w.end_array()
            }
        }
    }
}

impl Described for MolangList {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_core::molang::MolangList",
        type_id: TypeId::of::<Self>,
        special: Some(Special::MolangList),
        ..Descriptor::EMPTY
    };
}
