//! The rules on a biome's description and on the components the game reads for its own biomes
//! only.

use bedrock_addon_core::diagnostic::Severity;

use super::super::common::{biome, context, errors, has, loads, rejected};

/// The identifier is lower case and namespaced.
#[test]
fn the_identifier_is_lower_case_and_namespaced() {
    for identifier in ["Test:Upper", "plains", "test:a b"] {
        let found = rejected(&biome("1.26.30", identifier, ""), &context());
        assert!(
            has(
                &found,
                |c| matches!(c.id(), "biome_server/identifier"),
                Severity::Error,
                "identifier has an upper case letter or does not specify any namespace"
            ),
            "{identifier}"
        );
        assert_eq!(
            errors(&found)[0].location.json_path.to_string(),
            "minecraft:biome/description/identifier"
        );
    }
    loads(&biome("1.26.30", "test:a.b_c-d%e+f", ""), &context());
}

/// `multinoise_generation_rules` outside the `minecraft` namespace is unused;
/// the game logs it at level 3 and returns without the component,
/// the biome kept: a kept error.
#[test]
fn multinoise_rules_outside_minecraft_are_a_kept_error() {
    let rules = r#""minecraft:multinoise_generation_rules": {"weight": 0.4}"#;
    let document = loads(&biome("1.26.30", "test:x", rules), &context());
    assert!(has(
        document.diagnostics(),
        |c| matches!(c.id(), "biome_server/pre_caves"),
        Severity::Error,
        "Biome named: test:x contains minecraft:multinoise_generation_rules component which is a pre-caves and cliffs component and is unused for custom biomes"
    ));
    assert!(document.diagnostics().iter().all(|d| d.kept));
    let vanilla = loads(&biome("1.26.30", "minecraft:x", rules), &context());
    assert!(vanilla.diagnostics().is_empty());
}

/// A server biome checks no colour: a `map_tints` colour that is no hex text, or an array channel
/// outside 0..=255, loads and is told nothing (`biome_client`'s colour rule, `is_rgb` and
/// `clamped_channels`, is that family's own).
#[test]
fn a_map_tints_colour_is_not_checked() {
    let text = biome(
        "1.26.30",
        "test:tinted",
        r##""minecraft:map_tints": {"grass": {"type": "tint", "tint": "#zz"}, "foliage": [300, -1, 2]}"##,
    );
    let document = loads(&text, &context());
    let told: Vec<String> = document
        .diagnostics()
        .iter()
        .map(|d| format!("{:?} {}", d.code, d.location.json_path))
        .collect();
    assert!(told.is_empty(), "{told:#?}");
}
