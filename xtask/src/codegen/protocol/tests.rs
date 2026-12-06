//! What only `render` and `Definition::parse` decide, over a few lines of definition and a tree
//! held in memory: the order and the owners of versions, the files of a whole tree, the
//! directories no version owns. What one file of the module decides is tested in that file; the
//! shared definitions and readers are in `testing.rs`.

use super::testing::*;
use super::*;

/// Two versions, the later one written first.
const NEWEST_FIRST: &str = r#"versions![
    (2, "r/2", "2.0.0"): {
        packets: [
            % TextPacket: TextPacket,
        ] in v2::packets,
    },
    (1, "r/1", "1.0.0"): {
        raknet_version: 10,
        packets: [
            + TextPacket: TextPacket,
        ] in v1::packets,
    },
];"#;

/// Whether the generator has nothing to say against the tree.
fn accepts(definition: &str, tree: &Tree) -> bool {
    render(definition, tree).is_ok_and(|rendering| rendering.left_behind.is_none())
}

/// The error of a tree the generator rejects.
fn tree_error(definition: &str, tree: &Tree) -> Error {
    match render(definition, tree) {
        Err(error) => error,
        Ok(rendering) => rendering.left_behind.expect("the tree was accepted"),
    }
}

#[test]
fn a_definition_renders_every_file_the_generator_owns() {
    let files = rendered(THREE_VERSIONS, &tree_of(&[]));
    let paths: BTreeSet<&str> = files.keys().map(String::as_str).collect();
    assert_eq!(
        paths,
        BTreeSet::from([
            "protocol/Cargo.toml",
            "protocol/src/generated.rs",
            "versions/traits/src/generated.rs",
            "versions/v1/Cargo.toml",
            "versions/v1/src/generated.rs",
            "versions/v1/src/lib.rs",
            "versions/v2/Cargo.toml",
            "versions/v2/src/generated.rs",
            "versions/v2/src/lib.rs",
            "versions/v3/Cargo.toml",
            "versions/v3/src/generated.rs",
            "versions/v3/src/lib.rs",
        ])
    );
}

#[test]
fn an_in_path_that_does_not_start_with_a_version_module_is_rejected() {
    let old_syntax = THREE_VERSIONS.replace("in v2::types", "in crate::version::v2::types");
    assert_eq!(pointed_at(&definition_error(&old_syntax)), "crate");

    let no_such_version = THREE_VERSIONS.replace("in v2::types", "in v9::types");
    assert_eq!(pointed_at(&definition_error(&no_such_version)), "v9");
}

#[test]
fn an_item_owned_by_a_later_version_is_rejected() {
    let definition = THREE_VERSIONS.replace("in v2::types", "in v3::types");
    assert_eq!(pointed_at(&definition_error(&definition)), "v3");
}

#[test]
fn two_versions_of_one_module_are_rejected() {
    // Without an `as`, the second version 2 is `V2` and `v2` as well.
    let definition = THREE_VERSIONS.replace("(3, \"r/3\"", "(2, \"r/3\"");
    let error = definition_error(&definition);
    let second = definition.lines().position(|line| line.contains("r/3"));
    assert_eq!(Some(error.span().start().line), second.map(|line| line + 1));
}

/// The text of the message is the point: it is what a user reads, with the place in the
/// definition file it points at.
#[test]
fn a_definition_error_is_reported_with_its_place_in_the_file() {
    let definition = THREE_VERSIONS.replace("in v2::types", "in v9::types");
    let error = Error::Definition(definition_error(&definition));
    let line = definition.lines().position(|line| line.contains("v9"));
    let prefix = format!(
        "crates/network/versions/versions.def.rs:{}:14: ",
        line.unwrap() + 1
    );
    assert!(error.to_string().starts_with(&prefix), "{error}");
}

/// The text of the message is the point: it is what a user reads, and it opens with the file to
/// go to.
#[test]
fn an_error_message_starts_with_the_path_of_the_file_it_points_at() {
    let source = "crates/network/versions/v2/src/packets/text.rs: ";
    let cases = [
        (
            Error::SourceNamesLaterVersion {
                module: "v2".to_owned(),
                file: "packets/text.rs".to_owned(),
                name: "bedrock_network_version_v3".to_owned(),
            },
            source,
        ),
        (
            Error::SourceNamesOwnCrate {
                module: "v2".to_owned(),
                file: "packets/text.rs".to_owned(),
            },
            source,
        ),
        (
            Error::UnknownVersionDirectory {
                directory: "v4".to_owned(),
            },
            "crates/network/versions/v4: ",
        ),
        (
            Error::MissingMarker("# end generated: the version features"),
            "crates/network/protocol/Cargo.toml: ",
        ),
    ];
    for (error, path) in cases {
        let message = error.to_string();
        assert!(message.starts_with(path), "{message}");
    }
}

#[test]
fn two_versions_of_one_number_stay_in_the_order_of_the_file() {
    let definition = definition(HOTFIX);
    let modules = definition.versions.iter().map(|v| v.module.to_string());
    assert_eq!(modules.collect::<Vec<_>>(), ["v5", "v5hotfix", "v6"]);
}

#[test]
fn versions_come_out_in_protocol_order_whatever_the_order_of_the_file() {
    // The diff of version 2 is applied to version 1, which the file lists after it.
    let files = rendered(NEWEST_FIRST, &tree_of(&[]));
    assert_has(
        &files[V2_GENERATED],
        "type TextPacket = crate::packets::TextPacket;",
    );
    assert_has(&files[V2_GENERATED], "const RAKNET_VERSION: u8 = 10u8;");
    assert_has(
        &files[V1_GENERATED],
        "type TextPacket = crate::packets::TextPacket;",
    );
    let facade = table(&files[FACADE_MANIFEST]);
    assert_eq!(feature(&facade, "all"), ["v1", "v2"]);
    assert_eq!(feature(&facade, "default"), ["v2"]);
}

#[test]
fn an_item_added_twice_is_rejected() {
    // `v3` adds what `v1` added, where `%` would replace it.
    let definition =
        THREE_VERSIONS.replace("% LoginPacket: LoginPacket,", "+ LoginPacket: LoginPacket,");
    let error = definition_error(&definition);
    assert_eq!(pointed_at(&error), "LoginPacket");
    // The error is at the second `+`, not at the first.
    let added = definition.lines().enumerate();
    let second = added
        .filter(|(_, line)| line.contains("+ LoginPacket"))
        .last();
    assert_eq!(
        Some(error.span().start().line),
        second.map(|(index, _)| index + 1)
    );
}

#[test]
fn a_directory_that_is_no_version_of_the_definition_is_an_error() {
    // A version the definition no longer has, with sources and without.
    let mut trees = [
        tree_of(&[("v4", "lib.rs", "pub mod packets;")]),
        tree_of(&[]),
    ];
    trees[1].sources.insert("v4".to_owned(), Sources::new());
    for tree in &trees {
        let error = tree_error(THREE_VERSIONS, tree);
        assert!(
            matches!(&error, Error::UnknownVersionDirectory { directory } if directory == "v4"),
            "{error:?}"
        );
    }
}

#[test]
fn the_files_are_rendered_whatever_directory_is_left_behind() {
    // Deleting the directory of a removed version comes after the run that takes its name out
    // of the generated manifests: cargo loads no workspace that names a path that is gone.
    let tree = tree_of(&[("v4", "lib.rs", "pub mod packets;")]);
    let rendering = render(THREE_VERSIONS, &tree).unwrap();
    assert!(rendering.left_behind.is_some());

    let paths = rendering.outputs.iter().map(|output| output.path.as_str());
    let paths: BTreeSet<&str> = paths.collect();
    let without = rendered(THREE_VERSIONS, &tree_of(&[]));
    assert_eq!(paths, without.keys().map(String::as_str).collect());
    assert!(!paths.iter().any(|path| path.contains("v4")));
}

#[test]
fn the_directory_of_the_traits_crate_is_no_stray_version() {
    let tree = tree_of(&[("traits", "lib.rs", "mod generated;"), ("v1", "lib.rs", "")]);
    assert!(accepts(THREE_VERSIONS, &tree));
}

#[test]
fn a_version_named_like_the_traits_crate_is_rejected() {
    // `versions/traits` is the traits crate, whose package is `bedrock_network_version_traits`.
    let definition = THREE_VERSIONS.replace("    },\n];", "    } as Traits,\n];");
    assert_ne!(definition, THREE_VERSIONS);
    assert_eq!(pointed_at(&definition_error(&definition)), "Traits");
}

#[test]
fn a_version_named_like_another_crate_of_the_family_is_its_own_crate() {
    // `bedrock_network_version_core` is not `bedrock_network_core`.
    for name in ["Version", "Core", "Protocol", "Macros"] {
        let module = name.to_lowercase();
        let definition = THREE_VERSIONS
            .replace("    },\n];", &format!("    }} as {name},\n];"))
            .replace("in v3::", &format!("in {module}::"));
        let files = rendered(&definition, &tree_of(&[]));
        let manifest = format!("versions/{module}/Cargo.toml");
        assert!(files.contains_key(manifest.as_str()), "{name}");
    }
}

#[test]
fn only_a_version_crate_without_a_lib_rs_gets_one_to_start_from() {
    let tree = tree_of(&[
        ("v1", "lib.rs", "pub mod packets;"),
        ("v2", "packets/text.rs", ""),
    ]);
    let outputs = render(THREE_VERSIONS, &tree).unwrap().outputs;
    let scaffolds = outputs.iter().filter(|output| output.scaffold);
    let paths: Vec<&str> = scaffolds.map(|output| output.path.as_str()).collect();
    assert_eq!(paths, ["versions/v2/src/lib.rs", "versions/v3/src/lib.rs"]);
}
