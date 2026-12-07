//! The names a music pack's files go by, each derived from the header UUID of the pack.

use uuid::Uuid;

/// The UUID in lower case without its dashes.
pub fn compact_uuid(uuid: Uuid) -> String {
    uuid.simple().to_string()
}

/// The one sound event of the pack: the compact UUID in its own namespace, `<compact>:music`.
pub fn sound_event_name(uuid: Uuid) -> String {
    format!("{}:music", compact_uuid(uuid))
}

/// The path the sound event streams, without an extension: `sounds/<compact>`.
pub fn audio_path(uuid: Uuid) -> String {
    format!("sounds/{}", compact_uuid(uuid))
}

/// The pack's audio file: `sounds/<compact>.ogg`.
pub fn audio_file_path(uuid: Uuid) -> String {
    format!("{}.ogg", audio_path(uuid))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The UUID and the four strings of the game's own tests of the names.
    #[test]
    fn pack_uuid_derives_the_canonical_names() {
        let uuid = Uuid::parse_str("80d5002c-d2fe-4cfc-bb8d-4d9b3fd28b79").unwrap();
        assert_eq!(
            [
                compact_uuid(uuid),
                sound_event_name(uuid),
                audio_path(uuid),
                audio_file_path(uuid),
            ],
            [
                "80d5002cd2fe4cfcbb8d4d9b3fd28b79",
                "80d5002cd2fe4cfcbb8d4d9b3fd28b79:music",
                "sounds/80d5002cd2fe4cfcbb8d4d9b3fd28b79",
                "sounds/80d5002cd2fe4cfcbb8d4d9b3fd28b79.ogg",
            ]
        );
    }
}
