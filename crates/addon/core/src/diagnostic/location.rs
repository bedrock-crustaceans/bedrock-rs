//! Where a finding is: [`Location`].

use crate::pack_identity::{PackPath, PackRef};
use bedrock_addon_json::{JsonPath, Span};

/// Where a finding is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Location {
    /// The pack, when known.
    pub pack: Option<PackRef>,
    /// The file, when known.
    pub path: Option<PackPath>,
    /// Breadcrumb inside the file: `minecraft:block/components/minecraft:friction`.
    pub json_path: JsonPath,
    /// Byte range in the file, when the reader knows it (typed findings yes, `Value` findings no).
    pub span: Option<Span>,
}

impl Location {
    /// A location from its four parts: the pack, the file in it, the JSON path in the file and
    /// the byte range, each as far as it is known.
    ///
    /// The struct is `#[non_exhaustive]`, so this is the plain constructor outside the crate;
    /// [`Location::default`] is the location with none of the parts.
    pub fn new(
        pack: Option<PackRef>,
        path: Option<PackPath>,
        json_path: JsonPath,
        span: Option<Span>,
    ) -> Self {
        Self {
            pack,
            path,
            json_path,
            span,
        }
    }
}
