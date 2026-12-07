//! A pack authored and written back.

use bedrock_addon_family_music_pack::MusicPack;
use bedrock_addon_family_sound_definitions_server::{DurationInfo, DurationMode};
use bedrock_addon_json::WriteStyle;
use uuid::Uuid;

use crate::common::{
    AUDIO, CLIENT_PATH, EVENT, Files, Found, SERVER_PATH, UUID, client, definition, event, server,
    shown, sound, user_pack, valid_music_pack,
};

/// The pack's documents as `pack` writes them, in the valid pack's other files.
#[track_caller]
fn written(pack: &MusicPack) -> Files {
    let files = pack.files(WriteStyle::default()).expect("the pack writes");
    let paths: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(paths, [CLIENT_PATH, SERVER_PATH]);
    let mut texts = files
        .into_iter()
        .map(|(_, bytes)| String::from_utf8(bytes).expect("UTF-8"));
    Files {
        client: texts.next(),
        server: texts.next(),
        ..valid_music_pack()
    }
}

/// `written` loads with `findings` and is `pack` again.
#[track_caller]
fn loads_as(written: &Files, pack: &MusicPack, findings: &[Found]) {
    let loaded = written.load().expect("the written pack loads");
    assert_eq!(shown(loaded.diagnostics()), findings);
    assert_eq!(loaded.value(), pack);
}

#[test]
fn a_new_pack_is_the_games_user_pack() {
    let new = MusicPack::new(Uuid::from_u128(1), "Pack Track", "Pack Artist");
    let games = user_pack().load().expect("the pack loads");
    assert_eq!(&new, games.value());
}

#[test]
fn a_new_pack_writes_documents_that_load_as_it() {
    let uuid = Uuid::parse_str(UUID).unwrap();
    let mut pack = MusicPack::new(uuid, "Pack Track", "Pack Artist");
    pack.definition_mut().duration_info = Some(DurationInfo {
        mode: DurationMode::RealTime,
        seconds: 30.5,
    });
    loads_as(&written(&pack), &pack, &[]);
}

#[test]
fn a_loaded_pack_writes_back_what_it_read() {
    let kept = sound(AUDIO, true).replace('}', r#","volume":0.5,"zz_unread":1}"#);
    let tags = definition(EVENT).replace('}', r#","tags":{"mood":["calm","slow"]}}"#);
    let files = Files {
        client: Some(client(&event(EVENT, &kept))),
        server: Some(server(&tags)),
        ..valid_music_pack()
    };
    let pack = files.load().expect("the pack loads");
    // The member no reader knows is written back, so its note is there again.
    loads_as(&written(&pack), pack.value(), &shown(pack.diagnostics()));
}
