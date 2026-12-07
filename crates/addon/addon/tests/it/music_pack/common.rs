//! The music pack the stack test opens: the pack the game's loader test writes to disk, read
//! from the family's fixtures.

use bedrock_addon::families::music_pack::{
    CLIENT_SOUND_DEFINITIONS_PATH, SERVER_SOUND_DEFINITIONS_PATH,
};
use bedrock_addon::pack::{OpenOptions, Pack};
use bedrock_addon::storage::PackPath;

pub fn user_pack() -> Pack {
    let root = bedrock_addon_test_support::fixture::of("families/music_pack").join("user_pack");
    let files = [
        "manifest.json",
        CLIENT_SOUND_DEFINITIONS_PATH,
        SERVER_SOUND_DEFINITIONS_PATH,
        "sounds/00000000000000000000000000000001.ogg",
    ]
    .map(|path| {
        let bytes = std::fs::read(root.join(path)).unwrap();
        (PackPath::new(path).unwrap(), bytes::Bytes::from(bytes))
    });
    Pack::from_files(files, &OpenOptions::default()).expect("the pack opens")
}
