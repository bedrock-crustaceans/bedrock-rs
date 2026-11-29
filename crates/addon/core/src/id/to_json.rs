//! `ToJson`, `JsonKey` and `Described` for `Id<K>`: an identifier is a JSON string, written as
//! it was written (the text kept as read, never its canonical form).

use std::any::TypeId;
use std::borrow::Cow;

use bedrock_addon_json::descriptor::{Kind as Shape, Scalar};
use bedrock_addon_json::{Described, Descriptor, EncodeError, JsonKey, ToJson, Writer};

use super::{Id, Kind, Suffix, Syntax};

/// What a descriptor of an identifier says of its kind, behind the descriptor's `ext`: how
/// the kind is spelled, so a schema can give the string its pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IdKindInfo {
    /// `"block"`, `"entity"`: [`Kind::NAME`].
    pub name: &'static str,
    /// How the identifier is spelled.
    pub syntax: Syntax,
    /// A suffix the canonical form ignores.
    pub suffix: Suffix,
}

impl<K: Kind> ToJson for Id<K> {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.str(self.as_str())
    }
}

impl<K: Kind> JsonKey for Id<K> {
    fn json_key(&self) -> Cow<'_, str> {
        Cow::Borrowed(self.as_str())
    }
}

impl<K: Kind> Described for Id<K> {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_core::id::Id",
        type_id: TypeId::of::<Self>,
        kind: Shape::Scalar(Scalar::String),
        // Read and written through its text: no walk of a document's structure sees a scalar.
        via: true,
        ext: Some(&IdKindInfo {
            name: K::NAME,
            syntax: K::SYNTAX,
            suffix: K::SUFFIX,
        }),
        ..Descriptor::EMPTY
    };
}
