//! The experiments of a world, as the tests that load a whole install turn them on.

use bedrock_addon_core::load::{Experiment, Experiments};

/// Every experiment a world can turn on. A name the game has retired is no toggle: a world
/// keeps it and turns nothing on, so such an experiment is left off, as it is when a world is
/// read from disk.
#[must_use]
pub fn every_toggle() -> Experiments {
    let mut experiments = Experiments::new();
    for experiment in Experiment::ALL {
        // An experiment without a save name is one the game never turns on.
        if let Some(name) = experiment.save_name() {
            experiments.insert_save_name(name);
        }
    }
    experiments
}
