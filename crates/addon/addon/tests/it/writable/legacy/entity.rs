//! The entity in the legacy probe: the steps of its chain, and one test per band of versions
//! of its documents, each within the time one test is given.

use bedrock_addon::families::entity_server::history;
use bedrock_addon::load::LoadContext;

use super::probe::{StepRun, base_game};

/// The steps of the entity's chain, each run alone.
fn runs() -> Vec<StepRun> {
    steps![LoadContext::detached;
        history::v1_8_0::Entity,
        history::v1_10_0::Entity,
        history::v1_11_0::Entity,
        history::v1_12_0::Entity,
        history::v1_13_0::Entity,
        history::v1_15_0::Entity,
        history::v1_16_0::Entity,
        history::v1_16_100::Entity,
        history::v1_16_200::Entity,
        history::v1_17_10::Entity,
        history::v1_17_20::Entity,
        history::v1_18_0::Entity,
        history::v1_18_10::Entity,
        history::v1_18_20::Entity,
        history::v1_18_30::Entity,
        history::v1_19_0::Entity,
        history::v1_19_50::Entity,
        history::v1_19_60::Entity,
        history::v1_20_0::Entity,
        history::v1_20_60::Entity,
        history::v1_20_70::Entity,
        history::v1_20_80::Entity,
        history::v1_21_0::Entity,
        history::v1_21_10::Entity,
        history::v1_21_20::Entity,
        history::v1_21_40::Entity,
        history::v1_21_60::Entity,
        history::v1_21_70::Entity,
        history::v1_21_80::Entity,
        history::v1_21_89::Entity,
        history::v1_21_90::Entity,
        history::v1_21_100::Entity,
        history::v1_21_110::Entity,
        history::v1_21_120::Entity,
        history::v1_21_130::Entity,
        history::v1_26_0::Entity,
        history::v1_26_10::Entity,
        history::v1_26_20::Entity,
        history::v1_26_30::Entity,
        history::v1_26_40::Entity,
    ]
}

/// One test of the entity's documents of the versions from the first up to and without the
/// second.
macro_rules! entity_band {
    ($test:ident, $from:expr, $below:expr) => {
        legacy_families! {
            $test = "entity" in ($from, $below):
                ["entity_server"], ["minecraft:entity"], [
                ("a pack", bedrock_addon::families::entity_server::Entity, "entities/x.json", LoadContext::detached()),
                ("the base game", bedrock_addon::families::entity_server::Entity, "entities/x.json", base_game()),
            ], runs();
        }
    };
}

entity_band!(below_1_13, (0, 0, 0), (1, 13, 0));
entity_band!(from_1_13_below_1_15, (1, 13, 0), (1, 15, 0));
entity_band!(from_1_15_below_1_16_100, (1, 15, 0), (1, 16, 100));
entity_band!(from_1_16_100_below_1_20, (1, 16, 100), (1, 20, 0));
entity_band!(from_1_20_below_1_26, (1, 20, 0), (1, 26, 0));
// 1.26.0 and 1.26.10 each hold vanilla entity files of 5 to 6 KiB, the largest documents the
// probe has: each version is a test of its own.
entity_band!(from_1_26_below_1_26_10, (1, 26, 0), (1, 26, 10));
entity_band!(from_1_26_10_below_1_26_20, (1, 26, 10), (1, 26, 20));
entity_band!(from_1_26_20_below_1_26_30, (1, 26, 20), (1, 26, 30));
entity_band!(from_1_26_30_below_1_26_40, (1, 26, 30), (1, 26, 40));
entity_band!(from_1_26_40_below_1_26_50, (1, 26, 40), (1, 26, 50));
entity_band!(from_1_26_50, (1, 26, 50), (99, 0, 0));
