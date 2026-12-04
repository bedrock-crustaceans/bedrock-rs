//! `MolangFieldSpec`'s presets and builder reproduce the spec consts the families spell field
//! by field. Each literal below is copied from the file named; the builder form must equal it.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{
    Admission, BLOCK_STATE_QUERIES, EmptyRule, MolangFailure, MolangFieldSpec, MolangVersion,
    MolangVersionSource, OpsRule, ReaderKind,
};

const C13: MolangVersionSource = MolangVersionSource::Constant(MolangVersion::V13);

/// The particle family's `KEPT` (`families/particle/src/read.rs`) is this preset itself.
#[test]
fn the_kept_preset_is_the_default_with_its_error_kept() {
    assert_eq!(
        MolangFieldSpec::KEPT,
        MolangFieldSpec {
            error_kept: true,
            ..MolangFieldSpec::DEFAULT
        }
    );
}

#[test]
fn the_rejecting_preset_is_the_default_rejecting_the_document() {
    assert_eq!(
        MolangFieldSpec::REJECTING,
        MolangFieldSpec {
            on_failure: MolangFailure::RejectDocument,
            ..MolangFieldSpec::DEFAULT
        }
    );
}

/// Schema-validated, compiled when empty, rejecting: `shared/animation/src/molang.rs`
/// `ANIMATION_VALUE`, `families/render_controller/src/molang.rs` `SCHEMA_VALUE`,
/// `families/geometry/src/molang.rs` `BINDING` (three crates).
fn schema_value() -> MolangFieldSpec {
    MolangFieldSpec {
        reader: ReaderKind::SchemaValidated,
        version: MolangVersionSource::Pack,
        admission: Admission::Default,
        ops: OpsRule::All,
        empty: EmptyRule::Compile,
        on_failure: MolangFailure::RejectDocument,
        error_severity: Severity::Error,
        error_kept: false,
    }
}

#[test]
fn the_builder_spells_the_schema_value_spec() {
    assert_eq!(
        MolangFieldSpec::REJECTING
            .reader(ReaderKind::SchemaValidated)
            .compile_empty(),
        schema_value()
    );
}

/// feature's `WORLD_GEN`: the schema value with the world-gen admission.
#[test]
fn the_builder_spells_the_world_gen_spec() {
    assert_eq!(
        MolangFieldSpec::REJECTING
            .reader(ReaderKind::SchemaValidated)
            .compile_empty()
            .world_gen(),
        MolangFieldSpec {
            admission: Admission::WorldGen,
            ..schema_value()
        }
    );
}

/// Schema-validated, kept: `families/entity_server/src/validate.rs` `SET_PROPERTY`,
/// `families/entity_server/src/component/molang.rs` `LENIENT`, `families/entity_server/src/dynamic.rs`
/// `MEMBER`.
#[test]
fn the_builder_spells_the_schema_member_spec() {
    let member = MolangFieldSpec {
        reader: ReaderKind::SchemaValidated,
        error_severity: Severity::Error,
        error_kept: true,
        ..MolangFieldSpec::DEFAULT
    };
    assert_eq!(
        MolangFieldSpec::KEPT.reader(ReaderKind::SchemaValidated),
        member
    );
}

/// Tags at version 13, kept: `families/entity_server/src/component/value.rs` `DESCRIPTOR_TAGS`,
/// `families/entity_server/src/goal/molang.rs` `TAGS`, `families/item/src/component/mod.rs`
/// `BLOCK_TAGS_MOLANG`.
#[test]
fn the_builder_spells_the_tags_spec_at_version_13() {
    let descriptor_tags = MolangFieldSpec {
        version: C13,
        admission: Admission::Tags,
        error_severity: Severity::Error,
        error_kept: true,
        ..MolangFieldSpec::DEFAULT
    };
    assert_eq!(MolangFieldSpec::KEPT.version(C13).tags(), descriptor_tags);
}

/// Schema-validated, empty not compiled, rejecting: `families/attachable/src/validate.rs` and
/// `families/entity_client/src/validate.rs` `NAMED_SCRIPT` (and their aliases).
#[test]
fn the_builder_spells_the_named_script_spec() {
    let named_script = MolangFieldSpec {
        reader: ReaderKind::SchemaValidated,
        on_failure: MolangFailure::RejectDocument,
        ..MolangFieldSpec::DEFAULT
    };
    assert_eq!(
        MolangFieldSpec::REJECTING.reader(ReaderKind::SchemaValidated),
        named_script
    );
}

/// `held_item_scale`: attachable and `entity_client` `HELD_ITEM_SCALE`.
#[test]
fn the_builder_spells_the_held_item_scale_spec() {
    let held_item_scale = MolangFieldSpec {
        reader: ReaderKind::ScalarOrArray,
        empty: EmptyRule::Compile,
        on_failure: MolangFailure::RejectDocument,
        ..MolangFieldSpec::DEFAULT
    };
    assert_eq!(
        MolangFieldSpec::REJECTING
            .reader(ReaderKind::ScalarOrArray)
            .compile_empty(),
        held_item_scale
    );
}

/// `initialize` / `pre_animation`: attachable and `entity_client` `LOADER_SCRIPT`.
#[test]
fn the_builder_spells_the_loader_script_spec() {
    let loader_script = MolangFieldSpec {
        reader: ReaderKind::SchemaValidated,
        on_failure: MolangFailure::DropEntry,
        error_severity: Severity::Error,
        error_kept: true,
        ..MolangFieldSpec::DEFAULT
    };
    assert_eq!(
        MolangFieldSpec::KEPT
            .reader(ReaderKind::SchemaValidated)
            .on_failure(MolangFailure::DropEntry),
        loader_script
    );
}

/// The scatter members: `crates/addon/shared/scatter` and `families/feature/src/molang.rs` `SCATTER`.
#[test]
fn the_builder_spells_the_scatter_spec() {
    let scatter = MolangFieldSpec {
        reader: ReaderKind::LenientVersioned,
        version: MolangVersionSource::PackIgnoringObject,
        admission: Admission::WorldGen,
        ops: OpsRule::All,
        empty: EmptyRule::NoExpression,
        on_failure: MolangFailure::KeepLogged,
        error_severity: Severity::Error,
        error_kept: true,
    };
    assert_eq!(
        MolangFieldSpec::KEPT
            .reader(ReaderKind::LenientVersioned)
            .version(MolangVersionSource::PackIgnoringObject)
            .world_gen(),
        scatter
    );
}

/// Legacy item expressions at the item's format version: `families/item/src/expressions.rs`
/// `spec(..)` and `families/item/src/component/mod.rs` `FORMAT_VERSION_MOLANG`.
#[test]
fn the_builder_spells_the_item_format_version_specs() {
    let spec = |reader| MolangFieldSpec {
        reader,
        version: MolangVersionSource::FormatVersion,
        error_severity: Severity::Error,
        error_kept: true,
        ..MolangFieldSpec::DEFAULT
    };
    for reader in [
        ReaderKind::StrictVersioned,
        ReaderKind::ScalarOrArray,
        ReaderKind::SchemaValidated,
    ] {
        assert_eq!(
            MolangFieldSpec::KEPT
                .version(MolangVersionSource::FormatVersion)
                .reader(reader),
            spec(reader)
        );
    }
}

/// The block permutation conditions: `families/block_server/src/read.rs` `CONDITION` (cereal) and
/// `CONDITION_LEGACY`.
#[test]
fn the_builder_spells_the_block_condition_spec() {
    let condition = MolangFieldSpec {
        reader: ReaderKind::LenientVersioned,
        version: C13,
        admission: Admission::Default,
        ops: OpsRule::All,
        empty: EmptyRule::BlockNoExpression,
        on_failure: MolangFailure::KeepLogged,
        error_severity: Severity::Error,
        error_kept: true,
    };
    assert_eq!(
        MolangFieldSpec::KEPT
            .reader(ReaderKind::LenientVersioned)
            .version(C13)
            .empty(EmptyRule::BlockNoExpression),
        condition
    );
}

/// The legacy block permutation condition, `CONDITION_LEGACY`.
fn legacy_block_condition() -> MolangFieldSpec {
    MolangFieldSpec {
        reader: ReaderKind::SchemaValidated,
        version: MolangVersionSource::Pack,
        admission: Admission::Only(BLOCK_STATE_QUERIES),
        ops: OpsRule::NoAssignmentsOrRandom,
        empty: EmptyRule::NoExpression,
        on_failure: MolangFailure::RejectDocument,
        error_severity: Severity::Error,
        error_kept: false,
    }
}

#[test]
fn the_builder_spells_the_legacy_block_condition_spec() {
    assert_eq!(
        MolangFieldSpec::REJECTING
            .reader(ReaderKind::SchemaValidated)
            .only(BLOCK_STATE_QUERIES)
            .ops(OpsRule::NoAssignmentsOrRandom),
        legacy_block_condition()
    );
}

/// `CONDITION_OLD`: the legacy one, its entry dropped and the error kept.
#[test]
fn the_builder_spells_the_old_block_condition_spec() {
    assert_eq!(
        MolangFieldSpec::REJECTING
            .reader(ReaderKind::SchemaValidated)
            .only(BLOCK_STATE_QUERIES)
            .ops(OpsRule::NoAssignmentsOrRandom)
            .on_failure(MolangFailure::DropEntry)
            .kept(),
        MolangFieldSpec {
            on_failure: MolangFailure::DropEntry,
            error_kept: true,
            ..legacy_block_condition()
        }
    );
}

#[test]
fn error_severity_sets_the_severity() {
    let spec = MolangFieldSpec::DEFAULT.error_severity(Severity::Warning);
    assert_eq!(spec.error_severity, Severity::Warning);
}

#[test]
fn not_kept_undoes_kept() {
    assert_eq!(MolangFieldSpec::KEPT.not_kept(), MolangFieldSpec::DEFAULT);
}
