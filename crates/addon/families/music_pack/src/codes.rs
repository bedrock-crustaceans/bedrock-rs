//! The `music_pack` family's codes: the game's content-log lines, byte for byte, one for each of
//! its checks, in the order it makes them. Each id is `music_pack/<name>`, the name its constant's
//! in lower case. Each refuses the pack.

use bedrock_addon_core::diagnostic::{Class, CodeDef, CodeMeta, Kind};

/// A pack that is no music pack by its manifest. The argument is the pack's UUID.
pub static NOT_MUSIC_MODULE: CodeDef<1> = CodeDef::new(
    "music_pack/not_music_module",
    Kind::Pack,
    Class::Error,
    "pack {} has no music module",
)
.game("Music pack '{}' must use the music module type.");

/// A pack without `sounds/client_sound_definitions.json`. The argument is the pack's UUID.
pub static MISSING_CLIENT_DEFINITIONS: CodeDef<1> = CodeDef::new(
    "music_pack/missing_client_definitions",
    Kind::MissingRequired,
    Class::Error,
    "music pack {} has no client sound definitions",
)
.game("Music pack '{}' is missing client sound definitions.");

/// A client document that is no JSON, or whose root is no object. The argument is the pack's
/// UUID.
pub static MALFORMED_CLIENT_DEFINITIONS: CodeDef<1> = CodeDef::new(
    "music_pack/malformed_client_definitions",
    Kind::InvalidValue,
    Class::Error,
    "music pack {}: client sound definitions are no JSON object",
)
.game("Music pack '{}' has malformed client sound definitions.");

/// A client document that does not define the pack's sound event and no other. The arguments are
/// the pack's UUID and the sound event's name.
pub static NOT_ONE_CLIENT_EVENT: CodeDef<2> = CodeDef::new(
    "music_pack/not_one_client_event",
    Kind::InvalidValue,
    Class::Error,
    "music pack {}: the client sound events are not just {}",
)
.game("Music pack '{}' must contain only client sound event '{}'.");

/// A sound event with no sound or several. The argument is the sound event's name.
pub static NOT_ONE_SOUND: CodeDef<1> = CodeDef::new(
    "music_pack/not_one_sound",
    Kind::InvalidValue,
    Class::Error,
    "music event {} does not have one sound",
)
.game("Music event '{}' must contain exactly one sound.");

/// A sound that is not streamed, or is another path than the pack's. The arguments are the sound
/// event's name and the pack's streamed path.
pub static NOT_STREAMED: CodeDef<2> = CodeDef::new(
    "music_pack/not_streamed",
    Kind::InvalidValue,
    Class::Error,
    "music event {} does not stream {}",
)
.game("Music event '{}' must stream '{}'.");

/// A pack without `sounds/server_sound_definitions.json`. The argument is the pack's UUID.
pub static MISSING_SERVER_DEFINITIONS: CodeDef<1> = CodeDef::new(
    "music_pack/missing_server_definitions",
    Kind::MissingRequired,
    Class::Error,
    "music pack {} has no server sound definitions",
)
.game("Music pack '{}' is missing server sound definitions.");

/// A server document that does not define the pack's sound event and no other. The arguments are
/// the pack's UUID and the sound event's name.
pub static NOT_ONE_SERVER_DEFINITION: CodeDef<2> = CodeDef::new(
    "music_pack/not_one_server_definition",
    Kind::InvalidValue,
    Class::Error,
    "music pack {}: the server sound definitions are not just {}",
)
.game("Music pack '{}' must contain only server sound definition '{}'.");

/// A pack without its audio file. The arguments are the pack's UUID and the file's path.
pub static MISSING_AUDIO: CodeDef<2> = CodeDef::new(
    "music_pack/missing_audio",
    Kind::MissingRequired,
    Class::Error,
    "music pack {} has no audio file {}",
)
.game("Music pack '{}' is missing audio asset '{}'.");

/// Every definition of this module.
pub static ALL: &[&CodeMeta] = &[
    NOT_MUSIC_MODULE.meta(),
    MISSING_CLIENT_DEFINITIONS.meta(),
    MALFORMED_CLIENT_DEFINITIONS.meta(),
    NOT_ONE_CLIENT_EVENT.meta(),
    NOT_ONE_SOUND.meta(),
    NOT_STREAMED.meta(),
    MISSING_SERVER_DEFINITIONS.meta(),
    NOT_ONE_SERVER_DEFINITION.meta(),
    MISSING_AUDIO.meta(),
];
