//! A music pack through the composing crate: the manifest module type that opens it, and the
//! files of such a pack handed to `MusicPack::load`.

use bedrock_addon::families::music_pack::{
    CLIENT_SOUND_DEFINITIONS_PATH, MusicPack, SERVER_SOUND_DEFINITIONS_PATH,
};
use bedrock_addon::load::LoadContext;
use bedrock_addon::pack::PackType;
use bedrock_addon::storage::PackPath;

use crate::music_pack::common::user_pack;

#[test]
fn the_files_of_a_music_pack_load_as_its_track() {
    let pack = user_pack();
    assert_eq!(pack.pack_type(), PackType::Music);
    let read = |path| pack.read(&PackPath::from_static(path)).unwrap();
    let client = read(CLIENT_SOUND_DEFINITIONS_PATH);
    let server = read(SERVER_SOUND_DEFINITIONS_PATH);
    MusicPack::load(
        pack.id(),
        Some(&client),
        Some(&server),
        pack.paths().map(PackPath::as_str),
        &LoadContext::detached(),
    )
    .expect("the pack loads");
}
