//! The engine's loose entity documents of 1.26.60 (`tests/fixtures/engine/`) round-trip:
//! written, read back equal, written the same.

use crate::common::engine::{PUSHABLE_UPGRADE, TEST_MOBS, custom_projectile, engine, round_trips};
use crate::common::fixture;

#[test]
fn the_engine_s_test_mobs_round_trip() {
    for name in TEST_MOBS {
        round_trips(name, &engine(name));
    }
}

#[test]
fn the_engine_s_custom_projectile_template_round_trips() {
    round_trips("custom_projectile", &custom_projectile());
}

#[test]
fn the_engine_s_pushable_upgrade_documents_round_trip() {
    for (name, _) in PUSHABLE_UPGRADE {
        round_trips(name, &fixture(&format!("engine/{name}")));
    }
}
