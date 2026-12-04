//! The world gate of world start: the trim registries exist from base-game version 1.20.0.

use bedrock_addon_core::version::BaseGameVersion;
use bedrock_addon_family_item::trim::TrimData;

use super::common::{assert_empty, assert_full, no_pack_items, vanilla_items, world};

/// `TrailsAndTalesVersion.isCompatibleWith(baseGameVersion)`: both sides of 1.20.0.
#[test]
fn the_world_gate_opens_at_exactly_1_20_0() {
    for below in [
        world(1, 19, 99),
        world(1, 19, 80),
        world(1, 19, 0),
        world(1, 0, 0),
        world(0, 20, 0),
    ] {
        assert_empty(TrimData::for_world(&below));
    }
    for from in [
        world(1, 20, 0),
        world(1, 20, 1),
        world(1, 21, 0),
        world(1, 26, 20),
        world(2, 0, 0),
    ] {
        assert_full(TrimData::for_world(&from));
    }
}

/// A world of every version (`*`) or without a version passes the gate as it passes the
/// other base-game gates.
#[test]
fn a_world_of_any_or_no_version_has_the_table() {
    assert_full(TrimData::for_world(&BaseGameVersion::ANY));
    assert_full(TrimData::for_world(&BaseGameVersion::EMPTY));
    assert_full(TrimData::for_world(&BaseGameVersion::default()));
}

/// A never-compatible world does not pass the gate.
#[test]
fn an_incompatible_world_has_empty_registries() {
    assert_empty(TrimData::for_world(&BaseGameVersion::INCOMPATIBLE));
}

/// The gate and the filter together, as a server starts a world.
#[test]
fn an_old_world_stays_empty_through_the_filter() {
    let items = no_pack_items();
    let filtered = TrimData::for_world(&world(1, 19, 80)).filtered(&items, vanilla_items);
    assert_empty(&filtered);
}
