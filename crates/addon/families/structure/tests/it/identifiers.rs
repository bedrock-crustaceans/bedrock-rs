//! A structure's identifier and its file: `Structure::id_of` (the identifier a file is listed
//! under) and `Structure::path_of` (the file an identifier is read from first).

use bedrock_addon_core::id::StructureId;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_structure::Structure;

fn id(text: &str) -> StructureId {
    StructureId::parse(text)
}

/// The identifier `Structure::id_of` gives the file at `path`, as text.
fn id_of(path: &'static str) -> Option<String> {
    Structure::id_of(&PackPath::from_static(path)).map(|id| id.as_str().to_owned())
}

#[test]
fn only_files_under_structures_with_the_exact_extension_have_an_identifier() {
    assert_eq!(
        id_of("structures/a.mcstructure").as_deref(),
        Some("mystructure:a")
    );
    assert_eq!(id_of("structures/a/b.mcstructure").as_deref(), Some("a:b"));
    assert_eq!(
        id_of("structures/a/b/c.d.mcstructure").as_deref(),
        Some("a:b/c.d")
    );
    for path in [
        "other/a.mcstructure",
        "structuresx/a.mcstructure",
        "a.mcstructure",
        "structures/a.nbt",
        "structures/a.mcstructure.bak",
        "structures/a.Mcstructure",
        "structures/Foo/Bar.MCSTRUCTURE",
    ] {
        assert_eq!(id_of(path), None, "{path}");
    }
}

#[test]
fn a_nested_file_takes_its_first_folder_as_namespace() {
    let path = PackPath::from_static("structures/stuff/towers/diamond.mcstructure");
    assert_eq!(
        Structure::id_of(&path).unwrap().as_str(),
        "stuff:towers/diamond"
    );
    assert_eq!(Structure::path_of(&id("stuff:towers/diamond")), Some(path));
}

#[test]
fn an_identifier_without_a_namespace_has_no_path() {
    assert!(Structure::path_of(&id("house")).is_none());
    assert!(Structure::path_of(&id(":house")).is_none());
}

#[test]
fn path_of_keeps_the_case_of_the_identifier() {
    // The lookup builds the path exactly: vanilla on a case-insensitive storage would find
    // `Foo:Bar` in `structures/Foo/Bar.MCSTRUCTURE`; we find it on none.
    assert_eq!(
        Structure::path_of(&id("Foo:Bar")).unwrap().as_str(),
        "structures/Foo/Bar.mcstructure"
    );
}
