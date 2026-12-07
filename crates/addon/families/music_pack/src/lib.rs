//! Offline music packs: a pack type of its own (manifest module type `music`), never on a
//! world's behaviour or resource stack, holding one track: an audio file and the sound event
//! that streams it, described to the client in `sounds/client_sound_definitions.json` and to the
//! server in `sounds/server_sound_definitions.json`. The event and the file are named from the
//! pack's header UUID ([`sound_event_name`], [`audio_path`]).
//!
//! The game checks such a pack when it lists its music, and refuses it at the first check that
//! fails ([`codes`]). [`MusicPack::load`] reads a pack the way it does; the two documents are
//! read by the families that read their namesakes on the stacks.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod codes;
mod names;

use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics};
use bedrock_addon_core::document::{Content, Document, Rejected, unversioned};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::load::sound::read_json;
use bedrock_addon_core::pack_identity::{PackIdVersion, PackPath, PackRef, PackType};
use bedrock_addon_core::read::write::{array, object};
use bedrock_addon_core::versioning::Versioned;
use bedrock_addon_family_sound_definitions_client::history::v1_14_0;
use bedrock_addon_family_sound_definitions_client::{SoundDefinition, SoundDefinitions};
use bedrock_addon_family_sound_definitions_server::{MusicInfo, SoundMetadata, SoundMetadataFile};
use bedrock_addon_json::{EncodeError, JsonPath, Value, WriteStyle};
pub use names::{audio_file_path, audio_path, compact_uuid, sound_event_name};
use uuid::Uuid;

/// The client's description of the pack's sound event, relative to the pack root.
pub const CLIENT_SOUND_DEFINITIONS_PATH: &str = "sounds/client_sound_definitions.json";
/// The server's description of the pack's sound event, relative to the pack root.
pub const SERVER_SOUND_DEFINITIONS_PATH: &str = "sounds/server_sound_definitions.json";

/// The member of the client document that holds its sound events.
const EVENTS: &str = "sound_definitions";

/// The format the client document of a new pack is written in.
const CLIENT_FORMAT: &str = "1.26.50";

/// The track of a music pack: its two documents.
///
/// A value from [`load`](Self::load) or [`new`](Self::new) is one the game accepts. The members
/// of the server definition it does not check are open to edits
/// ([`definition_mut`](Self::definition_mut)).
#[derive(Clone, Debug, PartialEq)]
pub struct MusicPack {
    // Holds the pack's one sound event and no other member of `sound_definitions`.
    client: SoundDefinitions,
    // That event, as `client` has it.
    event: SoundDefinition,
    definition: SoundMetadata,
}

impl MusicPack {
    /// The track of a new pack whose header UUID is `uuid`, listed by `title` and `artist`: a
    /// `record` event that streams the pack's audio, and its server definition.
    ///
    /// The pack also needs a manifest with that header UUID and a module of type `music`, and
    /// its audio at [`audio_file_path`].
    pub fn new(uuid: Uuid, title: impl Into<String>, artist: impl Into<String>) -> Self {
        let name = sound_event_name(uuid);
        let path = audio_path(uuid);
        let sound = object([
            ("name", Value::from(path.as_str())),
            ("stream", Value::from(true)),
        ]);
        let event = object([
            ("category", Value::from("record")),
            ("sounds", array([sound])),
        ]);
        let client = object([
            ("format_version", Value::from(CLIENT_FORMAT)),
            (EVENTS, object([(name.as_str(), event)])),
        ]);
        let client = SoundDefinitions::from_json(client);
        // The document just built has the one event.
        let event = client.sound_definitions.values().next().cloned();
        Self {
            client,
            event: event.unwrap_or_default(),
            definition: SoundMetadata {
                sound_event_name: name,
                duration_info: None,
                music_info: Some(MusicInfo {
                    genres: None,
                    moods: None,
                    artist: Some(artist.into()),
                    title: Some(title.into()),
                }),
                tags: None,
                broadcast_range: None,
            },
        }
    }

    /// The pack's two documents, each at its path: the client's, then the server's. The audio
    /// file and the manifest are the pack's other files.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` when a number of a document is not finite.
    pub fn files(&self, style: WriteStyle) -> Result<Vec<(PackPath, Vec<u8>)>, EncodeError> {
        let mut client = Vec::new();
        self.client.write_json(&mut client, style)?;
        let mut server = Vec::new();
        SoundMetadataFile(vec![self.definition.clone()]).write_json(&mut server, style)?;
        Ok(vec![
            (PackPath::from_static(CLIENT_SOUND_DEFINITIONS_PATH), client),
            (PackPath::from_static(SERVER_SOUND_DEFINITIONS_PATH), server),
        ])
    }

    /// The client's sound event: one streamed sound, [`audio_path`].
    pub fn event(&self) -> &SoundDefinition {
        &self.event
    }

    /// The server's definition of the sound event.
    pub fn definition(&self) -> &SoundMetadata {
        &self.definition
    }

    /// The server's definition, to give it what the game keeps and does not check: the genres
    /// and moods, the duration, the tags, the broadcast range. The game refuses a pack whose
    /// definition has another `sound_event_name` than [`sound_event_name`].
    pub fn definition_mut(&mut self) -> &mut SoundMetadata {
        &mut self.definition
    }

    /// The title the game lists the track by, in `en_US`: `music_info.title`, when it is given
    /// and not empty.
    pub fn title(&self) -> Option<&str> {
        let title = self.definition.music_info.as_ref()?.title.as_deref()?;
        (!title.is_empty()).then_some(title)
    }

    /// `music_info.artist`; `""` when there is none.
    pub fn artist(&self) -> &str {
        let info = self.definition.music_info.as_ref();
        info.and_then(|info| info.artist.as_deref()).unwrap_or("")
    }

    /// Loads a music pack as the game does: `id` is the pack's identity, whose UUID names
    /// everything the pack holds, `client_json` and `server_json` are the bytes of its two
    /// documents (`None` when the pack has none) and `paths` names every file of the pack. The
    /// audio file is not read: the game asks only whether it is there.
    ///
    /// The client document is read as a resource pack's `sounds/sound_definitions.json` is (the
    /// game hands both to one function), so every format that file may have is read here, the
    /// old form without the wrapper included. The findings of a loaded pack are those of the two
    /// readers.
    ///
    /// With the reader comes what it takes a definition to say. To it, one whose
    /// `external_event_name` is a string has no `sounds`, so such an event is refused for the
    /// number of its sounds even when it lists the one streamed sound. The parser of the game's
    /// arm64 build 1.26.70 reads no member of that name and takes the `sounds`: it accepts such
    /// a pack.
    ///
    /// The pack's names are compared byte for byte, case included: the game keeps the entry's
    /// `name` as written and compares the streamed path by its length and bytes.
    ///
    /// A client document without `sound_definitions` is refused with two lines, the client
    /// reader's about the section and then the event check's: the game's parser logs the first
    /// and returns no event, and the check runs on what it returns. A server document with an
    /// empty list is refused by the definition check, not by its reader: the document type sets
    /// no minimum on the list.
    ///
    /// # Errors
    ///
    /// The pack is rejected at the first check that fails, in this order: the module type, the
    /// client document with its one event and that event's one streamed sound, the server
    /// document with its one definition, the audio file. The rejection holds what the readers
    /// found so far and then the line of that check; a server document its reader rejects has
    /// the reader's lines instead.
    pub fn load<'a>(
        id: &PackIdVersion,
        client_json: Option<&[u8]>,
        server_json: Option<&[u8]>,
        paths: impl IntoIterator<Item = &'a str>,
        cx: &LoadContext,
    ) -> Result<Document<MusicPack>, Rejected> {
        // The pack is no one file; its documents and rejections stand at the first it reads.
        let origin = unversioned::lone(&PackPath::from_static(CLIENT_SOUND_DEFINITIONS_PATH));
        let mut found = Diagnostics::default();
        let checked = || {
            if id.pack_type != PackType::Music {
                let code = codes::NOT_MUSIC_MODULE.with([id.uuid.to_string()]);
                return Err(line(code, "manifest.json", JsonPath::of_keys(["modules"])));
            }
            let (client, event) = client_document(id.uuid, client_json, cx, &mut found)?;
            let definition = server_definition(id.uuid, server_json, cx, &mut found)?;
            let audio = audio_file_path(id.uuid);
            if !paths.into_iter().any(|path| path == audio) {
                let code = codes::MISSING_AUDIO.with([id.uuid.to_string(), audio.clone()]);
                return Err(line(code, &audio, JsonPath::new()));
            }
            Ok(MusicPack {
                client,
                event,
                definition,
            })
        };
        match checked() {
            Ok(pack) => Ok(Document::new(pack, origin, unversioned::version(), found)),
            Err(lines) => {
                found.append(lines);
                Err(Rejected::new(origin, found))
            }
        }
    }
}

/// The line of a check, about `file`.
fn line(code: impl Into<Code>, file: &str, at: JsonPath) -> Diagnostics {
    let mut finding = Diagnostic::of(code).at(at);
    finding.location.pack = Some(PackRef::app_data());
    finding.location.path = PackPath::new(file).ok();
    let mut lines = Diagnostics::default();
    lines.push(finding);
    lines
}

/// The checks of the client document: it is there, a JSON object, defines the pack's sound event
/// and no other, and that event streams the pack's audio alone. Gives the document and that
/// event. What its reader found goes into `found`; the error is the line of the check that
/// failed.
fn client_document(
    uuid: Uuid,
    json: Option<&[u8]>,
    cx: &LoadContext,
    found: &mut Diagnostics,
) -> Result<(SoundDefinitions, SoundDefinition), Diagnostics> {
    let file = CLIENT_SOUND_DEFINITIONS_PATH;
    let Some(bytes) = json else {
        let code = codes::MISSING_CLIENT_DEFINITIONS.with([uuid.to_string()]);
        return Err(line(code, file, JsonPath::new()));
    };
    if !read_json(bytes).is_ok_and(|root| root.is_object()) {
        let code = codes::MALFORMED_CLIENT_DEFINITIONS.with([uuid.to_string()]);
        return Err(line(code, file, JsonPath::new()));
    }
    // The reader rejects only a text that is no JSON, which is out already.
    let document = SoundDefinitions::parse(&PackPath::from_static(file), bytes, cx)
        .map_err(|rejected| rejected.diagnostics)?;
    found.append(document.diagnostics().clone());
    let mut at = JsonPath::new();
    // From 1.14.0 on the events are under their member; an older document has them at its root.
    if document.version().parsed_as >= <v1_14_0::SoundDefinitions as Versioned>::VERSION {
        at.push(EVENTS);
    }
    let name = sound_event_name(uuid);
    // Counted and compared in the upgraded document: the typed map ignores the case of a name
    // and leaves out a member that is no object, where the game does neither.
    let events = document.json().get(EVENTS).and_then(Value::as_object);
    if !events.is_some_and(|events| events.len() == 1 && events.contains_key(&name)) {
        let code = codes::NOT_ONE_CLIENT_EVENT.with([uuid.to_string(), name]);
        return Err(line(code, file, at));
    }
    at.push(&name);
    at.push("sounds");
    // A member that is no object is no definition to the reader; the game registers an event
    // without a sound for it.
    let event = document.sound_definitions.values().next();
    let Some(event) = event.filter(|event| event.sounds.len() == 1) else {
        return Err(line(codes::NOT_ONE_SOUND.with([name]), file, at));
    };
    let path = audio_path(uuid);
    if !event
        .sounds
        .iter()
        .all(|sound| sound.stream && sound.name == path)
    {
        at.push_index(0);
        return Err(line(codes::NOT_STREAMED.with([name, path]), file, at));
    }
    let event = event.clone();
    Ok((document.into_value(), event))
}

/// The checks of the server document: it is there, its reader takes it, and it defines the
/// pack's sound event and no other. What the reader found goes into `found`; the error is the
/// line of the check that failed, or the reader's lines.
fn server_definition(
    uuid: Uuid,
    json: Option<&[u8]>,
    cx: &LoadContext,
    found: &mut Diagnostics,
) -> Result<SoundMetadata, Diagnostics> {
    let file = SERVER_SOUND_DEFINITIONS_PATH;
    let Some(bytes) = json else {
        let code = codes::MISSING_SERVER_DEFINITIONS.with([uuid.to_string()]);
        return Err(line(code, file, JsonPath::new()));
    };
    // A text the reader rejects has its lines alone: the check of the pack adds none.
    let document = SoundMetadataFile::parse(&PackPath::from_static(file), bytes, cx)
        .map_err(|rejected| rejected.diagnostics)?;
    found.append(document.diagnostics().clone());
    let name = sound_event_name(uuid);
    <[SoundMetadata; 1]>::try_from(document.into_value().0)
        .ok()
        .map(|[definition]| definition)
        .filter(|definition| definition.sound_event_name == name)
        .ok_or_else(|| {
            let code = codes::NOT_ONE_SERVER_DEFINITION.with([uuid.to_string(), name]);
            line(
                code,
                file,
                JsonPath::of_keys(["minecraft:server_sound_definitions"]),
            )
        })
}
