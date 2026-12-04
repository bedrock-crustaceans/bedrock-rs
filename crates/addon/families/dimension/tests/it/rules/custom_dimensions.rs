//! Part B of the validator: a custom dimension's identifier, and the default biome and clouds a
//! vanilla dimension may not change.

use super::{
    MINECRAFT_NAMESPACE, NETHER_END, NO_NAMESPACE, VANILLA, VANILLA_BIOME, VANILLA_CLOUDS,
};
use crate::common::*;

#[test]
fn a_vanilla_dimension_takes_no_default_biome() {
    // case-19 and -13 (a vanilla dimension with a default biome is rejected,
    // parameterised over the three vanilla identifiers).
    for identifier in VANILLA {
        let d = rejects(&render("case-19", &[identifier, "minecraft:plains"]));
        assert_eq!(errors(&d), [custom_failure(VANILLA_BIOME)], "{identifier}");
        assert_eq!(
            with_code(&d, "dimension/validation_failed")[0]
                .location
                .json_path
                .to_string(),
            "minecraft:dimension/components/minecraft:default_biome"
        );
    }
    let d = rejects(&render(
        "case-13",
        &["minecraft:overworld", "minecraft:plains"],
    ));
    assert_eq!(errors(&d), [custom_failure(VANILLA_BIOME)]);
}

#[test]
fn part_b_runs_after_a_failed_part_a() {
    // Part A runs first and part B still runs: the nether's height and its biome.
    let d = rejects(&render(
        "case-13",
        &["minecraft:nether", "minecraft:plains"],
    ));
    assert_eq!(
        errors(&d),
        [height_failure(NETHER_END), custom_failure(VANILLA_BIOME)]
    );
}

#[test]
fn a_custom_dimension_keeps_its_default_biome() {
    // case-3 / -19 with a custom identifier.
    for template in ["case-3", "case-19"] {
        let document = loads(&render(
            template,
            &["test:custom_dimension", "test:my_biome"],
        ));
        assert!(above_info(document.diagnostics()).is_empty(), "{template}");
    }
}

#[test]
fn a_custom_identifier_needs_a_namespace_other_than_minecraft() {
    // case-14 / -17 (a `minecraft`-namespaced and an unnamespaced custom dimension are
    // rejected). The game's namespace check lower-cases the identifier and wants exactly one
    // `:` between two non-empty parts, the name without white space.
    for template in ["case-14", "case-17"] {
        for (identifier, text) in [
            ("minecraft:custom_dimension", MINECRAFT_NAMESPACE),
            ("Minecraft:Custom", MINECRAFT_NAMESPACE),
            ("minecraft:Overworld", MINECRAFT_NAMESPACE),
            ("custom_dimension", NO_NAMESPACE),
            ("overworld", NO_NAMESPACE),
        ] {
            let d = rejects(&render(template, &[identifier]));
            assert_eq!(
                errors(&d),
                [custom_failure(text)],
                "{template} {identifier}"
            );
            assert_eq!(
                with_code(&d, "dimension/validation_failed")[0]
                    .location
                    .json_path
                    .to_string(),
                "minecraft:dimension/description/identifier"
            );
        }
    }
}

#[test]
fn a_custom_identifier_in_a_namespace_other_than_minecraft_loads() {
    // 1.26.60 part B replaces the three-identifier allowlist: no registration is needed. Any
    // `:` is a namespace for the rule against `minecraft`, and the rule that wants a namespace
    // takes any well-formed one.
    for template in ["case-14", "case-17"] {
        for identifier in [
            "test:custom_dimension",
            ":void",
            "a:b:c",
            "minecraft:a:b",
            "minecraft:a b",
        ] {
            let document = loads(&render(template, &[identifier]));
            assert!(
                above_info(document.diagnostics()).is_empty(),
                "{template} {identifier}"
            );
        }
    }
}

#[test]
fn a_vanilla_dimension_takes_no_clouds() {
    for identifier in VANILLA {
        let text = dimension(
            "1.26.50",
            identifier,
            &format!(r#""minecraft:clouds": {{"height": 192}}, {VOID}"#),
        );
        let d = rejects(&text);
        assert_eq!(errors(&d), [custom_failure(VANILLA_CLOUDS)], "{identifier}");
        assert_eq!(
            with_code(&d, "dimension/validation_failed")[0]
                .location
                .json_path
                .to_string(),
            "minecraft:dimension/components/minecraft:clouds"
        );
    }
    let d = rejects(&render("case-4", &["minecraft:overworld", "192"]));
    assert_eq!(errors(&d), [custom_failure(VANILLA_CLOUDS)]);
}

#[test]
fn the_default_biome_is_checked_before_the_clouds() {
    // The default biome is checked first; one failure is reported.
    let both = dimension(
        "1.26.50",
        "minecraft:the_end",
        &format!(
            r#""minecraft:default_biome": {{"biome": "minecraft:plains"}}, "minecraft:clouds": {{"height": 192}}, {VOID}"#
        ),
    );
    assert_eq!(errors(&rejects(&both)), [custom_failure(VANILLA_BIOME)]);
}
