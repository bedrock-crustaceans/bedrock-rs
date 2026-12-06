//! Reads of the 1.26 seed world (`tests/fixtures/level.tar.gz`, which `index.json` does not
//! list): its `level.dat` version info, its local player record, its 3D biome records and a
//! subchunk edited after a lazy read.

use std::io::Cursor;

use crate::common as support;

use bedrock_level::Greedy;
use bedrock_level::biome::Biomes;
use bedrock_level::player::PlayerData;
use bedrock_level::settings::LevelSettings;
use bedrock_level::subchunk::{BlockDef, PaletteEntry};
use bedrock_level::types::BlockPosition;
use bedrock_level::version::GameVersion;
use bedrock_level::{
    key::{Key, KeyVariant},
    subchunk::SubChunk,
};

#[test]
fn seed_world_level_dat_reports_the_1_26_13_version_info() {
    let tmp = support::unpack_seed_world();
    let dat_path = support::seed_world_dir(&tmp).join("level.dat");

    let data = std::fs::read(&dat_path).unwrap();
    let settings = LevelSettings::read(data.as_slice()).unwrap();

    let version = settings.version_info();
    assert_eq!(version.header_storage_version, 10);
    assert_eq!(version.storage_version, 10);
    assert_eq!(
        version.last_opened_with_version,
        GameVersion::new(1, 26, 13, 1, 0)
    );
    assert_eq!(
        version.minimum_compatible_client_version,
        Some(GameVersion::new(1, 26, 10, 0, 0))
    );
    assert_eq!(version.base_game_version, Some("*"));
    assert_eq!(version.network_version, Some(859));
    assert_eq!(version.inventory_version, Some("1.21.120"));
    assert_eq!(version.world_version, Some(1));
}

#[test]
#[ignore = "currently not properly implemented"]
fn seed_world_local_player_record_reads() {
    let (_tmp, db) = support::open_seed_world();
    let mut keys = db.keys().unwrap();

    for kv in &mut keys {
        let mut key_buf = Cursor::new(kv.key());
        let key = Key::deserialize(&mut key_buf);

        let Ok(key) = key else { continue };
        if matches!(key.data, KeyVariant::LocalPlayer) {
            let data = kv.value();
            let nbt = PlayerData::read(data.as_ref()).unwrap();
            println!("{nbt:#?}");
        }
    }
}

#[test]
fn seed_world_biome_records_round_trip() {
    let (_tmp, db) = support::open_seed_world();
    let mut keys = db.keys().unwrap();

    for kv in &mut keys {
        let mut key_buf = Cursor::new(kv.key());
        let Ok(key) = Key::deserialize(&mut key_buf) else {
            continue;
        };

        if key.data == KeyVariant::Biome3d {
            let mut value = Cursor::new(kv.value());
            let biome = Biomes::from_disk::<Greedy, _>(&mut value).unwrap();

            let mut writer = Cursor::new(Vec::new());
            biome.to_disk(&mut writer).unwrap();

            let value = writer.into_inner();
            let mut reader = Cursor::new(value.as_slice());
            let biome2 = Biomes::from_disk::<Greedy, _>(&mut reader).unwrap();

            assert_eq!(biome, biome2);
        }
    }
}

#[test]
fn seed_world_subchunk_keeps_blocks_set_after_a_lazy_read() {
    let (_tmp, db) = support::open_seed_world();
    let mut keys = db.keys().unwrap();

    for kv in &mut keys {
        let mut key_buf = Cursor::new(kv.key());
        let Ok(key) = Key::deserialize(&mut key_buf) else {
            continue;
        };

        if let KeyVariant::SubChunk { .. } = key.data {
            let mut buf = Vec::new();
            key.serialize(&mut buf).unwrap();

            let mut val = Cursor::new(db.get(buf).unwrap().unwrap());
            let mut chunk = SubChunk::from_disk_lazy(&mut val).unwrap();

            let layer = chunk.get_layer_mut(0).unwrap();
            for i in 0..40u8 {
                let block = BlockDef {
                    name: "test".to_string(),
                    states: indexmap::IndexMap::from([(
                        String::from("test2"),
                        nbtx::Value::Byte(i.cast_signed()),
                    )]),
                    version: Some(BlockDef::pack_version([1, 2, 3, 4])),
                };
                layer.set(BlockPosition(0, i, 0), block.clone());
                assert_eq!(
                    layer.get(BlockPosition(0, i, 0)),
                    Some(&PaletteEntry::Modern(block))
                );
            }

            break;
        }
    }
}
