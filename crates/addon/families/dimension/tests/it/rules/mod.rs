//! The findings of the 1.26.60 validator (`DimensionDocumentValidator`): part A judges the
//! height, part B what a custom or a vanilla dimension may hold, part C the generator.

mod custom_dimensions;
mod generator;
mod height;

use crate::common::*;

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

/// The texts of 1.26.20 and retail
/// 1.26.45 that 1.26.60 does not have are never reported, whatever input once raised them:
/// out-of-grid and inverted bounds, a missing overworld height, nether bounds, a custom or an
/// unnamespaced identifier, an unknown generator.
#[test]
fn no_text_gone_from_1_26_60_is_reported() {
    const GONE: [&str; 6] = [
        "Invalid dimension bounds.",
        "Invalid generator type.",
        "minecraft:dimension_bounds:",
        "currently only 'overworld', 'nether' and 'the_end' are supported",
        "Invalid dimension name '",
        "was ignored because it was already registered via scripting",
    ];
    let inputs = [
        dimension("1.21.60", "minecraft:overworld", &bounds(8, 64)),
        dimension("1.21.60", "minecraft:overworld", &bounds(16, 0)),
        dimension("1.21.60", "minecraft:overworld", &bounds(0, 0)),
        dimension("1.20.0", "minecraft:overworld", VOID),
        dimension("1.21.60", "minecraft:nether", &bounds(0, 16)),
        dimension("1.26.50", "custom:sky", VOID),
        dimension("1.26.50", "overworld", VOID),
        dimension("1.26.50", "Test:Void", VOID),
        dimension(
            "1.26.50",
            "custom:sky",
            r#""minecraft:generation": {"generator_type": "flat"}"#,
        ),
    ];
    for text in &inputs {
        let found = match load(text) {
            Ok(document) => document.diagnostics().clone(),
            Err(rejected) => rejected.diagnostics,
        };
        for finding in &found {
            let said = finding.code.to_string();
            assert!(
                GONE.iter().all(|gone| !said.contains(gone)),
                "{text}: {said}"
            );
        }
    }
}
