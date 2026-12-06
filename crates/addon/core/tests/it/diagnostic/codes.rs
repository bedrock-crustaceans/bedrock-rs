//! The code vocabulary: the ids of the core's definitions, and the ids that were considered for
//! codes and rejected, which no code may take.

use bedrock_addon_core::diagnostic::{Class, CodeDef, Kind, codes};

/// Ids that were considered for the core's codes and rejected: no definition of the core's may
/// take one. (`core/parse_error` and `core/value_not_allowed` are not among them: both are
/// definitions of the game's sentences.)
const REJECTED_IDS: &[&str] = &[
    "core/json_syntax",
    "core/invalid_json",
    "core/invalid_document",
    "core/malformed_envelope",
    "core/envelope_shape",
    "core/missing_field",
    "core/missing_textures",
    "core/wrong_type",
    "core/type_mismatch",
    "core/deserialize_error",
    "core/missing_version",
    "core/invalid_format_version",
    "core/invalid_version_shape",
    "core/invalid_version",
    "core/future_format_version",
    "core/constraint_violation",
    "core/out_of_range",
    "core/array_length",
    "core/empty_array",
    "core/invalid_uuid",
    "core/unknown_enum_value",
    "core/unknown_anim_type",
    "core/value_clamped",
    "core/color_channel_out_of_range",
    "core/empty_file",
    "core/molang_compile",
    "core/duplicate_definition",
    "core/duplicate_pack_id",
    "core/overridden",
    "core/shadowed_document",
    "core/io_error",
    "core/unknown_field",
    "core/cycle",
    "core/poi_tag_cycle",
    "core/unresolved_default",
    "core/undeclared_array",
    "core/unknown_parent_geometry",
    "core/unknown_parent_bone",
    "core/poi_unknown_block",
    "core/poi_unknown_tag",
    "core/missing_texture",
    "core/layer_image_missing",
    "core/reserved_namespace",
    "core/identifier_without_namespace",
    "core/invalid_identifier",
    "core/experiment_required",
    "core/texture_set_without_pbr_capability",
    "core/script_module_skipped",
    "core/script_entry_unsupported",
    "core/script_entry_missing",
    "core/module_not_permitted",
    "core/piece_id_ignored",
];

#[test]
fn no_rejected_id_is_a_core_definition() {
    let revived: Vec<_> = codes::ALL
        .iter()
        .map(|meta| meta.id())
        .filter(|id| REJECTED_IDS.contains(id))
        .collect();
    assert!(
        revived.is_empty(),
        "rejected ids used as codes: {revived:?}"
    );
}

/// A code declared by a definition beside its rule.
static DENSITY_OUT_OF_UNIT: CodeDef<1> = CodeDef::new(
    "fog/density_out_of_unit",
    Kind::InvalidValue,
    Class::Error,
    "fog density {} is outside [0, 1]",
);

/// A code is known by its stable id, `owner/name`; its name is the id's tail.
#[test]
fn a_specific_code_is_known_by_owner_and_name() {
    let code = DENSITY_OUT_OF_UNIT.with(["2"]);
    assert_eq!(code.id(), "fog/density_out_of_unit");
    assert_eq!(code.name(), "density_out_of_unit");
    assert_eq!(code.owner(), "fog");
}

/// No two definitions share an id, and every one is the core's.
#[test]
fn core_definition_ids_are_unique_and_the_cores() {
    let mut ids: Vec<&str> = codes::ALL.iter().map(|meta| meta.id()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), codes::ALL.len());
    for meta in codes::ALL {
        assert_eq!(meta.owner(), "core", "{}", meta.id());
    }
}
