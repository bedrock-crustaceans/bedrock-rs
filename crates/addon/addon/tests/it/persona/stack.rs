//! The persona-piece family on a pack stack: a pack opened from its manifest, the piece pack's
//! place on the stacks, and the pieces' files read by the geometry and animation families.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::persona::{PackKind, PersonaPiece};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{PackOrigin, PackRepository, PackType, StackSet, WorldPacks};

use crate::persona::common::{
    PIECE_PACK, behavior_pack, builtin_pack, load, manifest, meta, open, ordinary_pack, piece_pack,
};

/// The pack-wide names: `hat`, and the store name of a cool hat.
const NAMES: &str = "persona.hat.title=Hat\npersona.cool_hat.title=Cool Hat\n";

/// The stacks of a world that lists the piece pack as a resource pack.
fn stacks_with_the_listed_piece_pack() -> StackSet {
    let pack = piece_pack(&[("pieces/hat/hat.meta.json", &meta(""))]);
    let world = WorldPacks::parse(
        None,
        Some(format!(r#"[{{"pack_id": "{PIECE_PACK}", "version": [1, 0, 0]}}]"#).as_bytes()),
    )
    .expect("a world list");
    let mut repository = PackRepository::new();
    repository.add_pack(pack, PackOrigin::User);
    repository.stacks(&world, LoadOptions::default())
}

#[test]
fn a_piece_pack_is_never_served_on_a_resource_stack() {
    let stacks = stacks_with_the_listed_piece_pack();
    assert!(
        stacks
            .resource
            .packs()
            .all(|on_stack| on_stack.id().uuid != PIECE_PACK),
        "the piece pack is served as a resource pack"
    );
}

#[test]
fn a_listed_piece_pack_is_skipped_with_an_information_at_the_worlds_entry() {
    let stacks = stacks_with_the_listed_piece_pack();
    let found: Vec<_> = stacks
        .selection()
        .iter()
        .filter(|d| matches!(d.code.id(), "core/persona_piece_pack"))
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    // Adding to the stack has no kind check and no line: an information.
    assert_eq!(found[0].severity, Severity::Info);
    assert_eq!(
        found[0]
            .location
            .path
            .as_ref()
            .map(bedrock_addon::storage::PackPath::as_str),
        Some("world_resource_packs.json")
    );
    assert_eq!(found[0].location.json_path.to_string(), "0/pack_id");
}

#[test]
fn a_piece_packs_min_engine_version_is_ignored_with_a_warning() {
    let with = open(
        &manifest(PIECE_PACK, "persona_piece", Some("[1, 21, 0]")),
        &[("pieces/hat/hat.meta.json", &meta(""))],
    );
    let ignored = |pack: &bedrock_addon::pack::Pack| {
        pack.report()
            .diagnostics()
            .iter()
            .filter(|found| {
                matches!(found.code.id(), "core/ignored_property")
                    && found.severity == Severity::Warning
            })
            .count()
    };
    assert_eq!(ignored(&with), 1, "{:?}", with.report().diagnostics());
    let without = piece_pack(&[("pieces/hat/hat.meta.json", &meta(""))]);
    assert_eq!(ignored(&without), 0, "{:?}", without.report().diagnostics());
}

// A `Pack` is a `PieceSource` itself (`PersonaPiece::load_all(&pack)`), and a file that is
// indexed and not read is told apart from one the pack does not have.
#[test]
fn a_pack_is_a_piece_source() {
    use bedrock_addon::families::persona::PieceSource;
    use bedrock_addon::storage::PackPath;

    let pack = piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    let direct = PersonaPiece::load_all(&pack);
    assert_eq!(direct.kind, PackKind::PersonaPiece);
    assert_eq!(direct.pieces.len(), 1);
    assert_eq!(
        direct.pieces[0].meta.origin().path.as_str(),
        "pieces/hat/hat.meta.json"
    );
    assert!(direct.rejected.is_empty());
    assert_eq!(PieceSource::id(&pack), pack.id());
    assert_eq!(PieceSource::paths(&pack).count(), pack.paths().count());
    assert_eq!(
        PieceSource::read(&pack, &PackPath::from_static("pieces/none.json")),
        Err(std::io::ErrorKind::NotFound)
    );
    assert!(PieceSource::read(&pack, &PackPath::from_static("texts/en_US.lang")).is_ok());
    assert!(!PieceSource::name(&pack).is_empty());
}

#[test]
fn a_pack_with_a_persona_piece_module_is_a_persona_piece_pack() {
    let pack = piece_pack(&[("pieces/hat/hat.meta.json", &meta(""))]);
    assert_eq!(pack.pack_type(), PackType::PersonaPiece);
    assert_eq!(load(&pack).kind, PackKind::PersonaPiece);
}

#[test]
fn a_resource_pack_with_the_built_in_uuid_is_the_built_in_persona_pack() {
    let pack = builtin_pack(&[("pieces/hat/hat.meta.json", &meta(""))]);
    assert_eq!(pack.pack_type(), PackType::Resource);
    assert_eq!(load(&pack).kind, PackKind::BuiltIn);
}

#[test]
fn a_resource_pack_with_piece_files_is_served_as_an_ordinary_resource_pack() {
    let pack = ordinary_pack(&[("pieces/x/x.meta.json", "this is never parsed")]);
    assert_eq!(pack.pack_type(), PackType::Resource);
    assert_eq!(load(&pack).kind, PackKind::Ordinary);
    assert!(!pack.report().has_errors());
}

#[test]
fn a_behavior_pack_is_no_persona_piece_pack() {
    let pack = behavior_pack(&[("pieces/x/x.meta.json", "{}")]);
    assert_eq!(pack.pack_type(), PackType::Behavior);
    assert_eq!(load(&pack).kind, PackKind::Ordinary);
}
