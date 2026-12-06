//! `Limits`: the default bounds of a load, and a JSON document sized against the game's.

/// A JSON document larger than the game's limit of 128 MiB is refused; from 3·2²⁵ bytes (96 MiB) on
/// it is approaching the limit. Classified by length alone, so nothing large is allocated.
#[test]
fn a_json_document_is_sized_against_the_game_s_limits() {
    use bedrock_addon_core::load::{
        JSON_DOCUMENT_WARNING_BYTES, JsonDocumentSize, MAX_JSON_DOCUMENT_BYTES, json_document_size,
    };
    assert_eq!(MAX_JSON_DOCUMENT_BYTES, 134_217_728);
    assert_eq!(JSON_DOCUMENT_WARNING_BYTES, 100_663_296);
    assert_eq!(json_document_size(0), JsonDocumentSize::Within);
    assert_eq!(
        json_document_size(JSON_DOCUMENT_WARNING_BYTES - 1),
        JsonDocumentSize::Within
    );
    assert_eq!(
        json_document_size(JSON_DOCUMENT_WARNING_BYTES),
        JsonDocumentSize::Approaching
    );
    assert_eq!(
        json_document_size(MAX_JSON_DOCUMENT_BYTES),
        JsonDocumentSize::Approaching,
        "a document of exactly the limit is allowed; one byte more is not"
    );
    assert_eq!(
        json_document_size(MAX_JSON_DOCUMENT_BYTES + 1),
        JsonDocumentSize::TooLarge
    );
}
