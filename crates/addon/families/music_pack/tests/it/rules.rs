//! The checks that refuse a pack, one line for one fault, and their order: the module type, the
//! client document, the server document, the audio file.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_family_sound_definitions_server::SoundMetadataFile;

use crate::common::{
    AUDIO, AUDIO_FILE, CLIENT_PATH, EVENT, Files, Found, SERVER_PATH, UUID, client, client_reading,
    definition, event, finding, refused, server, shown, sound, valid_music_pack,
};

/// The valid pack with `client` as its client document.
fn with_client(client: String) -> Files {
    Files {
        client: Some(client),
        ..valid_music_pack()
    }
}

/// The valid pack with `server` as its server document.
fn with_server(server: String) -> Files {
    Files {
        server: Some(server),
        ..valid_music_pack()
    }
}

/// The valid pack with `client` is refused with what the client reader finds and then `line`.
#[track_caller]
fn refused_after_the_client_reader(client: String, line: Found) {
    let mut found = client_reading(&client);
    found.push(line);
    assert_eq!(refused(&with_client(client)), found);
}

fn not_music_module() -> Found {
    finding(
        "music_pack/not_music_module",
        "manifest.json",
        "modules",
        &[UUID],
    )
}

fn not_one_client_event() -> Found {
    finding(
        "music_pack/not_one_client_event",
        CLIENT_PATH,
        "sound_definitions",
        &[UUID, EVENT],
    )
}

fn not_one_sound() -> Found {
    finding(
        "music_pack/not_one_sound",
        CLIENT_PATH,
        &format!("sound_definitions/{EVENT}/sounds"),
        &[EVENT],
    )
}

fn not_streamed() -> Found {
    finding(
        "music_pack/not_streamed",
        CLIENT_PATH,
        &format!("sound_definitions/{EVENT}/sounds/0"),
        &[EVENT, AUDIO],
    )
}

fn missing_server_definitions() -> Found {
    finding(
        "music_pack/missing_server_definitions",
        SERVER_PATH,
        "",
        &[UUID],
    )
}

fn not_one_server_definition() -> Found {
    finding(
        "music_pack/not_one_server_definition",
        SERVER_PATH,
        "minecraft:server_sound_definitions",
        &[UUID, EVENT],
    )
}

#[test]
fn a_pack_without_client_definitions_is_refused() {
    let files = Files {
        client: None,
        ..valid_music_pack()
    };
    assert_eq!(
        refused(&files),
        [finding(
            "music_pack/missing_client_definitions",
            CLIENT_PATH,
            "",
            &[UUID]
        )]
    );
}

#[test]
fn client_definitions_that_are_no_json_object_are_refused() {
    for text in ["{", "[]", r#""x""#, "null"] {
        assert_eq!(
            refused(&with_client(text.to_owned())),
            [finding(
                "music_pack/malformed_client_definitions",
                CLIENT_PATH,
                "",
                &[UUID]
            )],
            "{text}"
        );
    }
}

#[test]
fn a_client_event_of_another_name_is_refused() {
    // Names are compared byte for byte, where the toolkit's identifiers ignore case.
    for name in ["test:wrong_music", &EVENT.to_uppercase()] {
        let files = with_client(client(&event(name, &sound(AUDIO, true))));
        assert_eq!(refused(&files), [not_one_client_event()], "{name}");
    }
}

#[test]
fn a_second_client_event_is_refused() {
    for second in [
        event("test:additional_music", &sound(AUDIO, true)),
        event(&EVENT.to_uppercase(), &sound(AUDIO, true)),
    ] {
        let events = format!("{},{second}", event(EVENT, &sound(AUDIO, true)));
        assert_eq!(
            refused(&with_client(client(&events))),
            [not_one_client_event()],
            "{second}"
        );
    }
}

#[test]
fn a_second_client_member_counts_even_when_it_is_no_object() {
    let events = format!(
        r#"{},"test:no_object":1"#,
        event(EVENT, &sound(AUDIO, true))
    );
    refused_after_the_client_reader(client(&events), not_one_client_event());
}

#[test]
fn an_event_without_exactly_one_sound_is_refused() {
    let one = sound(AUDIO, true);
    for sounds in [format!("{one},{one}"), String::new()] {
        let files = with_client(client(&event(EVENT, &sounds)));
        assert_eq!(refused(&files), [not_one_sound()], "[{sounds}]");
    }
}

#[test]
fn a_client_member_that_is_no_object_is_an_event_without_a_sound() {
    let events = format!(r#""{EVENT}":1"#);
    refused_after_the_client_reader(client(&events), not_one_sound());
}

#[test]
fn an_event_that_does_not_stream_its_sound_is_refused() {
    let unsaid = format!(r#""{AUDIO}""#);
    for entry in [sound(AUDIO, false), unsaid] {
        let files = with_client(client(&event(EVENT, &entry)));
        assert_eq!(refused(&files), [not_streamed()], "{entry}");
    }
}

#[test]
fn an_event_that_streams_another_path_is_refused() {
    for path in ["sounds/test_wrong_path", AUDIO_FILE, &AUDIO.to_uppercase()] {
        let files = with_client(client(&event(EVENT, &sound(path, true))));
        assert_eq!(refused(&files), [not_streamed()], "{path}");
    }
}

#[test]
fn findings_about_definitions_without_the_wrapper_are_at_the_member_as_written() {
    let files = with_client(format!("{{{}}}", event(EVENT, &sound(AUDIO, false))));
    assert_eq!(
        refused(&files),
        [finding(
            "music_pack/not_streamed",
            CLIENT_PATH,
            &format!("{EVENT}/sounds/0"),
            &[EVENT, AUDIO]
        )]
    );
}

#[test]
fn server_definitions_the_reader_rejects_are_refused_with_its_findings_alone() {
    let unknown_member = server(&definition(EVENT).replace('}', r#","volume":1}"#));
    // `{` is the text of the game's own test of a server document that does not parse.
    let unparsed = ["{", r#"{"format_version":"1.26.60","#].map(str::to_owned);
    for text in [unknown_member].into_iter().chain(unparsed) {
        let read = SoundMetadataFile::parse(
            &PackPath::from_static(SERVER_PATH),
            text.as_bytes(),
            &LoadContext::detached(),
        )
        .expect_err("the reader rejects the text");
        assert_eq!(
            refused(&with_server(text.clone())),
            shown(&read.diagnostics),
            "{text}"
        );
    }
}

#[test]
fn a_server_definition_of_another_name_is_refused() {
    for name in ["test:mismatched_music", &EVENT.to_uppercase()] {
        let files = with_server(server(&definition(name)));
        assert_eq!(refused(&files), [not_one_server_definition()], "{name}");
    }
}

#[test]
fn any_other_number_of_server_definitions_than_one_is_refused() {
    let two = format!(
        "{},{}",
        definition(EVENT),
        definition("test:additional_music")
    );
    for definitions in [two, String::new()] {
        let files = with_server(server(&definitions));
        assert_eq!(
            refused(&files),
            [not_one_server_definition()],
            "[{definitions}]"
        );
    }
}

#[test]
fn a_pack_without_its_audio_file_is_refused() {
    let files = Files {
        paths: vec!["manifest.json", CLIENT_PATH, SERVER_PATH],
        ..valid_music_pack()
    };
    assert_eq!(
        refused(&files),
        [finding(
            "music_pack/missing_audio",
            AUDIO_FILE,
            "",
            &[UUID, AUDIO_FILE]
        )]
    );
}

#[test]
fn a_wrong_module_type_hides_every_other_fault() {
    let files = Files {
        pack_type: PackType::Resource,
        client: None,
        server: None,
        paths: Vec::new(),
        ..valid_music_pack()
    };
    assert_eq!(refused(&files), [not_music_module()]);
}

#[test]
fn a_client_fault_hides_server_and_audio_faults() {
    let files = Files {
        client: Some(client(&event("test:wrong_music", &sound(AUDIO, true)))),
        server: Some(server(&definition("test:mismatched_music"))),
        paths: Vec::new(),
        ..valid_music_pack()
    };
    assert_eq!(refused(&files), [not_one_client_event()]);
}

#[test]
fn a_server_fault_hides_the_audio_fault() {
    let files = Files {
        server: None,
        paths: Vec::new(),
        ..valid_music_pack()
    };
    assert_eq!(refused(&files), [missing_server_definitions()]);
}

#[test]
fn client_definitions_without_the_section_are_told_by_the_reader_then_the_event_check() {
    let text = r#"{"format_version":"1.26.50"}"#.to_owned();
    refused_after_the_client_reader(text, not_one_client_event());
}
