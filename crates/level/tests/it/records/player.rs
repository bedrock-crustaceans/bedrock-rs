//! `crate::player` against real fixture worlds: the player keys the corpus holds.
//!
//! The remote-player two-hop (`player_<id>` / `player_server_<id>`) has no real example anywhere
//! in the corpus: every fixture's only player record is `~local_player`. These tests pin that
//! absence as a checked fact, so it is noticed if a future fixture import changes it.
//!
//! They do not assert that every `~local_player` record decodes as
//! [`bedrock_level::player::PlayerData`]: at least one fixture (`v1_12`, a pre-flattening world)
//! fails that decode today, because `PlayerData` requires an `InventoryItem` field the real
//! record of that era does not carry.

use crate::common as support;

use bedrock_level::key::{Key, KeyVariant};
use bedrock_level::player::{parse_player_client_key, remote_player_client_ids};

use std::io::Cursor;

/// No fixture has any `player_`-prefixed (remote player) key.
#[test]
fn no_fixture_has_a_remote_player_key() {
    for fixture in support::fixtures() {
        let (_tmp, db) = fixture.open();

        let remote_ids =
            remote_player_client_ids(&db).unwrap_or_else(|e| panic!("{}: {e}", fixture.name));
        assert!(
            remote_ids.is_empty(),
            "{}: expected no remote player_<id> keys, found {}",
            fixture.name,
            remote_ids.len()
        );

        let mut keys = db
            .keys()
            .unwrap_or_else(|e| panic!("{}: {e}", fixture.name));
        for kv in &mut keys {
            assert!(
                parse_player_client_key(&kv.key()).is_none(),
                "{}: found a player_<id> key even though remote_player_client_ids saw none",
                fixture.name
            );
        }
    }
}

/// Every fixture has exactly one `~local_player` key.
#[test]
fn every_fixture_has_exactly_one_local_player_record() {
    for fixture in support::fixtures() {
        let (_tmp, db) = fixture.open();

        let mut keys = db
            .keys()
            .unwrap_or_else(|e| panic!("{}: {e}", fixture.name));
        let mut local_player_count = 0usize;
        for kv in &mut keys {
            let key_bytes = kv.key();
            let mut cursor = Cursor::new(key_bytes.as_ref());
            if let Ok(key) = Key::deserialize(&mut cursor)
                && key.data == KeyVariant::LocalPlayer
            {
                local_player_count += 1;
            }
        }
        assert_eq!(
            local_player_count, 1,
            "{}: expected exactly one ~local_player record",
            fixture.name
        );
    }
}
