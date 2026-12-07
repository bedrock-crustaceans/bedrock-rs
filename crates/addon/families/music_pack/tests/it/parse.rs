//! The packs the game accepts, and what it shows of them.

use crate::common::{
    AUDIO, EVENT, client, client_reading, definition, event, server, server_reading, shown, sound,
    user_pack, valid_music_pack,
};

#[test]
fn the_games_user_pack_loads_without_findings() {
    let pack = user_pack().load().expect("the pack loads");
    assert_eq!(shown(pack.diagnostics()), []);
    let sounds: Vec<(&str, bool)> = pack
        .event()
        .sounds
        .iter()
        .map(|sound| (sound.name.as_str(), sound.stream))
        .collect();
    assert_eq!(sounds, [("sounds/00000000000000000000000000000001", true)]);
    assert_eq!(
        pack.definition().sound_event_name,
        "00000000000000000000000000000001:music"
    );
    assert_eq!(pack.title(), Some("Pack Track"));
    assert_eq!(pack.artist(), "Pack Artist");
}

#[test]
fn a_definition_without_music_info_shows_no_title_and_no_artist() {
    let pack = valid_music_pack().load().expect("the pack loads");
    assert_eq!(shown(pack.diagnostics()), []);
    assert_eq!(pack.title(), None);
    assert_eq!(pack.artist(), "");
}

#[test]
fn an_empty_title_is_no_title() {
    let mut files = valid_music_pack();
    files.server = Some(server(&format!(
        r#"{{"sound_event_name":"{EVENT}","music_info":{{"title":""}}}}"#
    )));
    assert_eq!(files.load().expect("the pack loads").title(), None);
}

#[test]
fn client_definitions_without_the_wrapper_load() {
    let mut files = valid_music_pack();
    files.client = Some(format!("{{{}}}", event(EVENT, &sound(AUDIO, true))));
    let pack = files.load().expect("the pack loads");
    assert_eq!(pack.event().sounds.len(), 1);
}

#[test]
fn what_the_two_readers_find_travels_with_a_loaded_pack() {
    let odd_category = event(EVENT, &sound(AUDIO, true)).replace("record", "odd");
    let client = client(&odd_category);
    let no_time = r#""duration_info":{"mode":"real_time","seconds":0}"#;
    let server = server(&definition(EVENT).replace('}', &format!(",{no_time}}}")));
    let mut found = client_reading(&client);
    found.extend(server_reading(&server));

    let mut files = valid_music_pack();
    files.client = Some(client);
    files.server = Some(server);
    let pack = files.load().expect("the pack loads");
    assert_eq!(shown(pack.diagnostics()), found);
}
