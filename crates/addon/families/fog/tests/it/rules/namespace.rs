//! The namespace rule: only the base game may name a fog in the `minecraft` namespace.

use bedrock_addon_core::diagnostic::{Kind, Severity};

use crate::common::{base_game, count, expect_at, lines, loaded, named, pack, parse, rejected};

const NAMESPACE: &str = "Invalid fog identifier namespace. \"minecraft\" namespace cannot be used.";

/// The rule has its own line and no closing one.
#[test]
fn the_minecraft_namespace_is_refused_outside_the_base_game() {
    for version in ["1.21.90", "1.26.20"] {
        let d = rejected(parse(&named(version, "minecraft:fog_x", ""), &pack()));
        expect_at(
            &d,
            "fog/minecraft_namespace",
            Severity::Error,
            NAMESPACE,
            "minecraft:fog_settings/description/identifier",
        );
        assert_eq!(d.len(), 1, "{version}: {:?}", lines(&d));
    }
}

#[test]
fn a_namespace_that_merely_starts_like_minecraft_loads() {
    loaded(parse(&named("1.26.20", "minecraft2:fog_x", ""), &pack()));
    loaded(parse(&named("1.26.20", "my:minecraft", ""), &pack()));
}

#[test]
fn the_minecraft_namespace_is_refused_in_any_case() {
    for version in ["1.21.90", "1.26.20"] {
        let d = rejected(parse(&named(version, "Minecraft:fog_x", ""), &pack()));
        assert_eq!(
            count(&d, "fog/minecraft_namespace", Severity::Error),
            1,
            "{version}"
        );
    }
}

#[test]
fn the_base_game_may_use_the_minecraft_namespace() {
    for version in ["1.21.90", "1.26.20"] {
        let document = loaded(parse(&named(version, "minecraft:fog_x", ""), &base_game()));
        assert!(document.diagnostics().is_empty());
        assert_eq!(document.namespace(), "minecraft");
    }
}

/// Without a colon the whole identifier is the namespace.
#[test]
fn a_bare_minecraft_identifier_is_in_the_minecraft_namespace() {
    for identifier in ["minecraft", "MINECRAFT"] {
        let d = rejected(parse(&named("1.26.20", identifier, ""), &pack()));
        assert_eq!(
            count(&d, "fog/minecraft_namespace", Severity::Error),
            1,
            "{identifier}"
        );
    }
    loaded(parse(&named("1.26.20", "minecraft", ""), &base_game()));
}

#[test]
fn a_bare_identifier_is_its_own_namespace() {
    let document = loaded(parse(&named("1.26.20", "myfog", ""), &pack()));
    assert_eq!(document.namespace(), "myfog");
}

/// The namespace is checked after the parser: a refused document reports the parser's reason
/// only.
#[test]
fn a_document_that_fails_validation_is_not_asked_for_its_namespace() {
    let d = rejected(parse(
        &named(
            "1.26.20",
            "minecraft:x",
            r#""distance": {"air": {"fog_start": 9, "fog_end": 1}}"#,
        ),
        &pack(),
    ));
    assert_eq!(
        d.iter()
            .filter(|f| f.kind() == Kind::Identifier && f.severity == Severity::Error)
            .count(),
        0,
        "{:?}",
        lines(&d)
    );
    assert_eq!(count(&d, "fog/failed_to_validate", Severity::Error), 1);
}
