//! The two packs of the game's own tests of its music pack parser: the one it writes to disk
//! (`tests/fixtures/user_pack`) and the one it builds in memory, each part of it replaceable.

use bedrock_addon_core::diagnostic::Diagnostic;
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackIdVersion, PackPath, PackType};
use bedrock_addon_core::version::SemVersion;
use bedrock_addon_family_music_pack::MusicPack;
use bedrock_addon_family_sound_definitions_client::SoundDefinitions;
use bedrock_addon_family_sound_definitions_server::SoundMetadataFile;
use uuid::Uuid;

/// The pack UUID of the game's tests of the names.
pub const UUID: &str = "80d5002c-d2fe-4cfc-bb8d-4d9b3fd28b79";
/// The sound event, the streamed path and the audio file of the pack [`UUID`].
pub const EVENT: &str = "80d5002cd2fe4cfcbb8d4d9b3fd28b79:music";
pub const AUDIO: &str = "sounds/80d5002cd2fe4cfcbb8d4d9b3fd28b79";
pub const AUDIO_FILE: &str = "sounds/80d5002cd2fe4cfcbb8d4d9b3fd28b79.ogg";

pub const CLIENT_PATH: &str = "sounds/client_sound_definitions.json";
pub const SERVER_PATH: &str = "sounds/server_sound_definitions.json";

/// What a pack is loaded from.
pub struct Files {
    pub uuid: &'static str,
    pub pack_type: PackType,
    pub client: Option<String>,
    pub server: Option<String>,
    pub paths: Vec<&'static str>,
}

impl Files {
    pub fn load(&self) -> Result<Document<MusicPack>, Rejected> {
        let id = PackIdVersion::new(
            Uuid::parse_str(self.uuid).unwrap(),
            SemVersion::new(1, 0, 0),
            self.pack_type,
        );
        MusicPack::load(
            &id,
            self.client.as_deref().map(str::as_bytes),
            self.server.as_deref().map(str::as_bytes),
            self.paths.iter().copied(),
            &LoadContext::detached(),
        )
    }
}

/// The pack the game's parser tests build, which loads without a line.
pub fn valid_music_pack() -> Files {
    Files {
        uuid: UUID,
        pack_type: PackType::Music,
        client: Some(client(&event(EVENT, &sound(AUDIO, true)))),
        server: Some(server(&definition(EVENT))),
        paths: vec!["manifest.json", CLIENT_PATH, SERVER_PATH, AUDIO_FILE],
    }
}

/// The pack the game's loader test writes into `music_tracks/user_pack`.
pub fn user_pack() -> Files {
    let root = bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(root.join("user_pack").join(path)).unwrap();
    Files {
        uuid: "00000000-0000-0000-0000-000000000001",
        pack_type: PackType::Music,
        client: Some(read(CLIENT_PATH)),
        server: Some(read(SERVER_PATH)),
        paths: vec![
            "manifest.json",
            CLIENT_PATH,
            SERVER_PATH,
            "sounds/00000000000000000000000000000001.ogg",
        ],
    }
}

/// A client document with the members `events` of `sound_definitions`.
pub fn client(events: &str) -> String {
    format!(r#"{{"format_version":"1.26.50","sound_definitions":{{{events}}}}}"#)
}

/// The member of the sound event `name` with the entries `sounds`.
pub fn event(name: &str, sounds: &str) -> String {
    format!(r#""{name}":{{"category":"record","sounds":[{sounds}]}}"#)
}

pub fn sound(path: &str, stream: bool) -> String {
    format!(r#"{{"name":"{path}","stream":{stream}}}"#)
}

/// A server document with the elements `definitions`.
pub fn server(definitions: &str) -> String {
    format!(
        r#"{{"format_version":"1.26.60","minecraft:server_sound_definitions":[{definitions}]}}"#
    )
}

pub fn definition(name: &str) -> String {
    format!(r#"{{"sound_event_name":"{name}"}}"#)
}

/// A finding as `(code, file, JSON path, arguments)`.
pub type Found = (&'static str, String, String, Vec<String>);

pub fn finding(code: &'static str, file: &str, at: &str, args: &[&str]) -> Found {
    let args = args.iter().map(|&arg| arg.to_owned()).collect();
    (code, file.to_owned(), at.to_owned(), args)
}

pub fn shown<'a>(diagnostics: impl IntoIterator<Item = &'a Diagnostic>) -> Vec<Found> {
    diagnostics
        .into_iter()
        .map(|d| {
            let file = d.location.path.as_ref().map_or("", |path| path.as_str());
            (
                d.code.id(),
                file.to_owned(),
                d.location.json_path.to_string(),
                d.code.args().to_vec(),
            )
        })
        .collect()
}

/// What the reader of the document `path` finds in `text`, which it takes and has something
/// to say about.
#[track_caller]
fn reading<T: Content>(path: &'static str, text: &str) -> Vec<Found> {
    let path = PackPath::from_static(path);
    let document = T::parse(&path, text.as_bytes(), &LoadContext::detached())
        .expect("the reader takes the text");
    let found = shown(document.diagnostics());
    assert!(!found.is_empty(), "the reader says nothing of {text}");
    found
}

#[track_caller]
pub fn client_reading(text: &str) -> Vec<Found> {
    reading::<SoundDefinitions>(CLIENT_PATH, text)
}

#[track_caller]
pub fn server_reading(text: &str) -> Vec<Found> {
    reading::<SoundMetadataFile>(SERVER_PATH, text)
}

/// The findings the pack is refused with.
#[track_caller]
pub fn refused(files: &Files) -> Vec<Found> {
    match files.load() {
        Ok(loaded) => panic!("the pack loads: {:?}", shown(loaded.diagnostics())),
        Err(rejected) => shown(&rejected.diagnostics),
    }
}
