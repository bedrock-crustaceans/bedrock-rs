//! The envelope of a written document ([`write_envelope`]): the one place a family's writer
//! spells `"format_version"`.

use bedrock_addon_json::Object;

use super::{BETA_VERSION, EnvelopeCheck, Family};
use crate::version::FormatVersion;
use bedrock_addon_json::UnknownMembers;
use bedrock_addon_json::Value;

/// The whole document of family `F` at `version`: `{ "format_version": version,
/// F::PAYLOAD_KEY: payload, ..extras }`, the members in that order, the version written
/// `"beta"` for [`BETA_VERSION`]. On the raw-text path (`F::ENVELOPE` reads the root struct from
/// the whole text at `version`) the payload is the document, and it is returned unchanged:
/// a raw-text struct writes its own root, root members included, so `extras` is not written.
///
/// This is the envelope the generated history enum's `to_json` writes (`__macro::document_json`), as a
/// [`Value`].
///
/// The envelopes the families still build by hand in this shape, version first, one payload
/// key, then the root extras, are those of structs on the raw-text path, which write their own
/// root: particle's 1.10.0 struct, `biome_client`'s legacy structs, fog's older structs,
/// biome's 1.21.110 struct and block's legacy document (and its legacy writer). Dimension, attachable and `entity_client` read their root struct
/// from the whole text (`EnvelopeCheck::Never`): the struct writes its own envelope, version and
/// root members included, and this returns it unchanged. Recipe (the key per
/// recipe kind, the version member left out when there is none), the spawn legacy writer (an
/// optional version), dialogue (the version as written) and feature (the key per feature type)
/// are the shape but not of one family's `PAYLOAD_KEY`, or not always with a version.
///
/// Not this shape, and kept as their own writers: animation, `animation_controller`,
/// `render_controller` and geometry (`format_version` beside a member that is not a family
/// payload; geometry writes `debug` between them and changes shape by version), `texture_atlas`
/// (`format_version` is a passthrough member), `block_client` (the version among the block keys),
/// persona (an optional envelope) and `sound_definitions` (its upgrade steps edit the document in
/// place).
pub fn write_envelope<F: Family>(
    version: FormatVersion,
    payload: Value,
    extras: &UnknownMembers,
) -> Value {
    if raw_text::<F>(version) {
        return payload;
    }
    let written: Value = if version == BETA_VERSION {
        "beta".into()
    } else {
        version.to_string().into()
    };
    let mut root = Object::new();
    root.insert("format_version", written);
    root.insert(F::PAYLOAD_KEY, payload);
    for (key, value) in extras.iter() {
        root.insert(key, value.clone());
    }
    root.into()
}

/// Whether a document of `version` is read on the raw-text path, where the payload is the
/// whole document and no envelope is checked.
pub(crate) fn raw_text<F: Family>(version: FormatVersion) -> bool {
    match F::ENVELOPE.check {
        EnvelopeCheck::Always | EnvelopeCheck::Uncounted => false,
        EnvelopeCheck::Never => true,
        EnvelopeCheck::From(minimum) => version < minimum,
    }
}
