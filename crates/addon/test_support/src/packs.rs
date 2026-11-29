//! Packs of a stack, as the tests name them.

use bedrock_addon_core::pack_identity::{PackIdVersion, PackRef, PackType};
use bedrock_addon_core::version::SemVersion;
use uuid::Uuid;

/// The pack at stack `index` (0 is the top): `pack {index}`, version 1.0.0, of `pack_type`,
/// its uuid the index plus one.
#[must_use]
pub fn stack_pack(index: usize, pack_type: PackType) -> PackRef {
    PackRef::new(
        index,
        PackIdVersion::new(
            Uuid::from_u128(index as u128 + 1),
            SemVersion::new(1, 0, 0),
            pack_type,
        ),
        format!("pack {index}"),
    )
}
