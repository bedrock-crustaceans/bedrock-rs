//! The findings of the 1.26.60 validator (`DimensionDocumentValidator`): part A judges the
//! height, part B what a custom or a vanilla dimension may hold, part C the generator.

mod custom_dimensions;
mod generator;
mod height;

// The content-log texts of the validator.
const NOT_POSITIVE: &str = "Dimension height range: height_range must be greater than zero";
const NETHER_END: &str =
    "Dimension height range: nether and the end do not support custom height values";
const MIN_Y_GRID: &str = "Dimension min y: min_y must be divisible by 16";
const ABOVE_512: &str = "Dimension height range: min_y plus height_range must not exceed 512";
const NO_NAMESPACE: &str = "Custom dimensions need to have a namespace!";
const MINECRAFT_NAMESPACE: &str = "Custom dimensions cannot have the minecraft namespace!";
const VANILLA_BIOME: &str = "Cannot change the default value of vanilla dimensions biomes!";
const VANILLA_CLOUDS: &str = "Cannot change the default height of vanilla dimensions clouds!";
const GENERATOR: &str = "minecraft:generation: generator_type unsupported";

/// The three vanilla dimensions.
const VANILLA: [&str; 3] = [
    "minecraft:overworld",
    "minecraft:nether",
    "minecraft:the_end",
];
