//! Format 1.21.120: `ambient_sounds` with `{asset, chance}` additions and underwater sounds;
//! the last format read from the whole document, envelope included.

use super::BiomeClientPayload;
use crate::BiomeClient as Newest;
use crate::component::BiomeClientComponent;
use bedrock_addon_core::versioning::{Legacy, LegacyStep, UpgradeCx};

/// A client biome of format `[1.21.120, 1.21.130)`. A version between the two (1.21.125)
/// is read by this struct.
pub type BiomeClient = Legacy<BiomeClientPayload<BiomeClientComponent>, 1, 21, 120>;

/// The step to 1.21.130: `description` and `components`
/// move into the payload struct; `format_version` stays in the envelope, and unknown members
/// of the root (reported when the document was read) have no place there.
impl LegacyStep<1, 21, 120> for BiomeClientPayload<BiomeClientComponent> {
    type Next = Newest;

    fn step(this: BiomeClient, _: &mut UpgradeCx<'_>) -> Newest {
        let biome = this.0;
        Newest {
            description: biome.description,
            components: biome.components,
        }
    }
}
