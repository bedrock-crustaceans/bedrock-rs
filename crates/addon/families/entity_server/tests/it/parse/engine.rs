//! The engine's loose entity documents of 1.26.60 (`tests/fixtures/engine/`): every mob a
//! server test spawns must load, so each loads without a warning or an error.

use crate::common::engine::{
    PUSHABLE_UPGRADE, TEST_MOBS, custom_projectile, engine, loads_cleanly,
};
use crate::common::fixture;

#[test]
fn the_engine_s_test_mobs_load_without_a_warning() {
    for name in TEST_MOBS {
        loads_cleanly(name, &engine(name));
    }
}

#[test]
fn the_engine_s_custom_projectile_template_loads_without_a_warning() {
    loads_cleanly("custom_projectile", &custom_projectile());
}

#[test]
fn the_engine_s_pushable_upgrade_documents_load_without_a_warning() {
    for (name, _) in PUSHABLE_UPGRADE {
        loads_cleanly(name, &fixture(&format!("engine/{name}")));
    }
}
