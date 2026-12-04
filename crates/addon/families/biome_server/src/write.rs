//! Reading and writing [`Biome`] and [`Beta`] as version structs: the payload object (core's
//! `write_envelope` puts it in its document).

use super::read::{BetaPayload, Payload, V1_26_30, read_as};
use super::{Beta, Biome, Description};
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::ComponentMap;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{BETA_VERSION, ParseCx, VersionStruct, Versioned};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};
use bedrock_addon_shared_biome::{beta_object, payload_object};

use super::component::BiomeComponent;

/// The payload object: `description` and `components`; the writer adds the document's unknown
/// members after them.
pub(crate) fn object(
    description: &Description,
    components: &ComponentMap<BiomeComponent>,
) -> Result<Value, EncodeError> {
    Ok(payload_object(
        description,
        components.to_json_with(bedrock_addon_core::schema::write_value)?,
    )?
    .into())
}

impl Versioned for Biome {
    const VERSION: FormatVersion = V1_26_30;
}

impl VersionStruct for Biome {
    fn parse(slice: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        let payload = read_as::<Payload>(slice, Self::VERSION, cx, d)?;
        Some(Self {
            description: payload.description,
            components: payload.components.0,
        })
    }

    fn write(&self) -> Result<Value, EncodeError> {
        object(&self.description, &self.components)
    }
}

impl Versioned for Beta {
    const VERSION: FormatVersion = BETA_VERSION;
}

impl VersionStruct for Beta {
    fn parse(slice: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        let beta = read_as::<BetaPayload>(slice, BETA_VERSION, cx, d)?;
        Some(Self {
            description: beta.payload.description,
            components: beta.payload.components.0,
            environment_attributes: beta.environment_attributes,
        })
    }

    fn write(&self) -> Result<Value, EncodeError> {
        beta_object(
            &self.description,
            self.components
                .to_json_with(bedrock_addon_core::schema::write_value)?,
            self.environment_attributes.as_ref(),
        )
    }
}
