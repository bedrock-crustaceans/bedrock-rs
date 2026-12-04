//! `biomes_client.json` merged over the resource stack and read from the merged value.

mod findings;

mod merge;

mod values;

mod vanilla;

// The water surface a client biome and the legacy file give together.
#[cfg(feature = "biome_client")]
mod water_surface;
