//! The conditions of `description.item` under the client catalogue, at the pack's Molang
//! version, and `scripts.parent_setup`. The other description members are in `members.rs`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{Molang, pack_molang_version};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_attachable::{Condition, ItemBinding};

use crate::common::*;

/// The two versions whose structs declare `item`.
const WITH_ITEM: [&str; 2] = ["1.10.0", "1.26.0"];

/// A `demo:ghost` of `version` whose `item` is `{ "example:wand": <condition> }`.
fn bound(version: &str, condition: &str) -> String {
    ghost(
        version,
        &format!(r#""item": {{"example:wand": {condition}}}"#),
    )
}

/// The stored condition of `example:wand`.
#[cfg(feature = "molang")]
fn stored(document: &bedrock_addon_family_attachable::Attachable) -> &Molang {
    match &document.description.own.item {
        Some(ItemBinding::Conditional(members)) => &members["example:wand"],
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_item_condition_takes_the_pack_s_molang_version() {
    let text = fixture("vanilla/diamond_helmet.player.json");
    let mut seen = Vec::new();
    for (a, b, c) in [(1, 16, 0), (1, 21, 100)] {
        let document = loaded(attachable(&text, &rp(a, b, c)));
        let expected = pack_molang_version(Some(&MinEngineVersion::new(a, b, c)));
        let Some(ItemBinding::Conditional(members)) = &document.description.own.item else {
            panic!("{:?}", document.description.own.item);
        };
        let Molang::Expr(source) = &members["minecraft:diamond_helmet"] else {
            panic!("{members:?}");
        };
        assert_eq!(source.raw_version(), Some(expected));
        // The binding holds the same source.
        let (_, condition) = document.binding().unwrap();
        let Condition::Molang(bound) = condition else {
            panic!("{condition:?}");
        };
        assert_eq!(bound.raw_version(), Some(expected));
        seen.push(expected);
    }
    // The two packs are on either side of a Molang version: never the document's 1.10.0.
    assert_ne!(seen[0], seen[1]);
}

#[test]
fn every_item_member_takes_the_pack_s_molang_version() {
    let members = r#""item": {"example:b": "q.is_sneaking", "example:a": "q.is_baby"}"#;
    for version in WITH_ITEM {
        let document = loaded(attachable(&ghost(version, members), &rp(1, 16, 0)));
        let expected = pack_molang_version(Some(&MinEngineVersion::new(1, 16, 0)));
        let Some(ItemBinding::Conditional(members)) = &document.description.own.item else {
            panic!("{:?}", document.description.own.item);
        };
        for (key, value) in members {
            let Molang::Expr(source) = value else {
                panic!("{key}");
            };
            assert_eq!(source.raw_version(), Some(expected), "{key}");
        }
    }
}

#[cfg(feature = "molang")]
mod compiled {
    use super::*;

    const ITEM_AT: &str = "minecraft:attachable/description/item";

    #[test]
    fn an_item_condition_on_the_owner_compiles_clean() {
        let text = bound(
            "1.10.0",
            r#""query.owner_identifier == 'minecraft:player'""#,
        );
        let document = loaded(attachable(&text, &cx()));
        silent(document.diagnostics());
        assert!(matches!(stored(&document), Molang::Expr(_)));
    }

    #[test]
    fn an_item_condition_with_a_client_only_query_compiles_clean() {
        let text = bound("1.10.0", r#""query.distance_from_camera < 8""#);
        silent(loaded(attachable(&text, &cx())).diagnostics());
    }

    #[test]
    fn an_item_condition_on_is_on_screen_compiles_clean() {
        let text = bound("1.26.0", r#""query.is_on_screen""#);
        silent(loaded(attachable(&text, &cx())).diagnostics());
    }

    #[test]
    fn parent_setup_compiles_clean_at_every_version() {
        let members = r#""scripts": {"parent_setup": "variable.helmet_layer_visible = 0.0;"}"#;
        for version in ["1.8.0", "1.10.0", "1.26.0"] {
            let document = loaded(attachable(&ghost(version, members), &cx()));
            silent(document.diagnostics());
        }
    }

    /// The schema types `parent_setup` as Molang at every version: a text the parser rejects
    /// fails the file, the 1.8.0 one inside the `v1_8` check.
    #[test]
    fn a_parent_setup_that_does_not_compile_fails_the_file_at_every_version() {
        let members = r#""scripts": {"parent_setup": "variable.x = (;"}"#;
        for version in ["1.8.0", "1.10.0", "1.26.0"] {
            let d = rejected(attachable(&ghost(version, members), &cx()));
            expect_at(
                &d,
                "core/invalid_molang",
                Severity::Error,
                "minecraft:attachable/description/scripts/parent_setup",
            );
        }
    }

    #[test]
    fn an_item_condition_with_an_unknown_query_fails_the_file_at_its_member() {
        for version in ["1.10.0", "1.26.0"] {
            let d = rejected(attachable(&bound(version, r#""query.not_a_query""#), &cx()));
            let invalid: Vec<_> = d
                .iter()
                .filter(|f| f.code.id() == "core/invalid_molang")
                .collect();
            assert!(!invalid.is_empty());
            for found in &invalid {
                assert_eq!(found.severity, Severity::Error);
                assert_eq!(
                    found.location.json_path.to_string(),
                    format!("{ITEM_AT}/example:wand")
                );
            }
            assert!(
                invalid.iter().any(|f| f.to_string().contains(
                    "Failed to resolve query query.not_a_query.  Either the query does not exist or it is not supported in this context."
                )),
                "{}",
                lines(&d).join("\n")
            );
        }
    }

    #[test]
    fn an_item_condition_that_does_not_compile_fails_the_file() {
        for version in ["1.10.0", "1.26.0"] {
            let d = rejected(attachable(&bound(version, r#""q.is_sneaking &&""#), &cx()));
            expect_at(
                &d,
                "core/invalid_molang",
                Severity::Error,
                &format!("{ITEM_AT}/example:wand"),
            );
        }
    }

    #[test]
    fn an_item_member_that_does_not_bind_is_compiled_too() {
        // Every member is still schema-validated.
        let members = r#""item": {"example:a": "q.is_sneaking", "example:b": "q.is_sneaking &&"}"#;
        let d = rejected(attachable(&ghost("1.10.0", members), &cx()));
        expect_at(
            &d,
            "core/invalid_molang",
            Severity::Error,
            &format!("{ITEM_AT}/example:b"),
        );
    }

    #[test]
    fn the_item_string_form_is_never_compiled() {
        // `"item": "q.is_sneaking &&"` is an item name (an odd one): never compiled.
        let document = loaded(attachable(
            &ghost("1.10.0", r#""item": "q.is_sneaking &&""#),
            &cx(),
        ));
        none(document.diagnostics(), "core/invalid_molang");
    }
}

#[cfg(not(feature = "molang"))]
#[test]
fn without_the_molang_feature_an_item_condition_that_does_not_compile_loads() {
    // Vanilla rejects the file by the schema's Molang compile: without the compile
    // check nothing can tell, and the binding is kept.
    let document = loaded(attachable(&bound("1.10.0", r#""q.is_sneaking &&""#), &cx()));
    none(document.diagnostics(), "core/invalid_molang");
    assert!(
        find(
            document.diagnostics(),
            "core/molang_not_checked",
            Severity::Info
        )
        .is_some()
    );
    assert!(document.binding().is_some());
}
