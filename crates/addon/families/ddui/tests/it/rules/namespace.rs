//! The namespace rule of roots, compositions and styles: an add-on pack may not use
//! `minecraft`, a shipped pack must. The validators run
//! only on a file whose parse succeeded.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

#[test]
fn an_add_on_root_in_the_minecraft_namespace_is_refused() {
    let text = named("minecraft:x");
    let d = rejects(root(&text));
    assert_eq!(
        found(&d),
        [
            error("ddui/external_namespace", ROOT_ID, EXTERNAL),
            failed_to_load()
        ]
    );
    assert_eq!(spanned(&text, d.iter().next().unwrap()), r#""minecraft:x""#);
}

/// The client looks for the bytes `minecraft` anywhere in the identifier. The game prints the
/// one line; we add an info that the identifier is not in the `minecraft` namespace and is
/// refused all the same.
#[test]
fn minecraft_anywhere_in_an_add_on_identifier_is_refused_with_a_namespace_note() {
    for identifier in [
        "demo:minecraft_style",
        "notminecraft:x",
        "demo:xminecraft",
        "minecraftx:y",
        "a:b:minecraft",
    ] {
        assert_eq!(
            found(&rejects(root(&named(identifier)))),
            [
                error("ddui/external_namespace", ROOT_ID, EXTERNAL),
                info("core/namespace_rule", ROOT_ID, "namespace rule failed"),
                failed_to_load()
            ],
            "{identifier}"
        );
    }
}

#[test]
fn the_namespace_test_is_case_sensitive_and_needs_the_whole_word() {
    for identifier in [
        "Minecraft:x",
        "MINECRAFT:x",
        "demo:Minecraft",
        "minecraf:t",
        "mine:craft",
    ] {
        let document = loads(root(&named(identifier)));
        assert!(document.diagnostics().is_empty(), "{identifier}");
    }
}

#[test]
fn a_shipped_root_without_minecraft_is_refused() {
    for identifier in ["demo:x", "Minecraft:x", "minecraf:t"] {
        assert_eq!(
            found(&rejects(root_in(&named(identifier), &cx(E20, true)))),
            [
                error("ddui/builtin_namespace", ROOT_ID, BUILTIN),
                failed_to_load()
            ],
            "{identifier}"
        );
    }
}

#[test]
fn a_shipped_root_with_minecraft_anywhere_loads() {
    for identifier in ["demo:minecraft_x", "minecraft:x", "notminecraft:x"] {
        let document = loads(root_in(&named(identifier), &cx(E20, true)));
        assert!(document.diagnostics().is_empty(), "{identifier}");
    }
}

/// The rule holds for compositions: an add-on's `minecraft:` composition is refused, a
/// shipped one loads.
#[test]
fn an_add_on_composition_in_the_minecraft_namespace_is_refused() {
    let text = composition_json("minecraft:c", "", DIVIDER);
    assert_eq!(
        found(&rejects(composition(&text))),
        [
            error("ddui/external_namespace", COMPOSITION_ID, EXTERNAL),
            failed_to_load()
        ]
    );
    loads(composition_in(&text, &cx(E20, true)));
}

/// A shipped composition outside `minecraft` is refused, an add-on's loads.
#[test]
fn a_shipped_composition_without_minecraft_is_refused() {
    let text = composition_json("demo:c", "", DIVIDER);
    assert_eq!(
        found(&rejects(composition_in(&text, &cx(E20, true)))),
        [
            error("ddui/builtin_namespace", COMPOSITION_ID, BUILTIN),
            failed_to_load()
        ]
    );
    loads(composition(&text));
}

/// The validators run after a successful parse only.
#[test]
fn a_file_that_fails_the_parse_is_not_validated() {
    let text = root_json("minecraft:x", r#"{ "component": "Nope" }"#);
    let rejected = rejects(root(&text));
    let got = found(&rejected);
    assert!(
        rejected
            .iter()
            .all(|f| f.code.kind() != bedrock_addon_core::diagnostic::Kind::Identifier),
        "{got:#?}"
    );
}

/// The functional-test root is `minecraft:test_form`: an add-on pack may not load it.
// Source: GDK Dev-1.26.2004 `data/test/assets/OreUIDataDrivenScreenTests/TestRP/ddui/root/`.
#[test]
fn the_test_pack_s_root_is_refused_from_an_add_on_pack() {
    let text = fixture("test_pack/root/testpack_form.json");
    assert_eq!(
        found(&rejects(root(&text))),
        [
            error("ddui/external_namespace", ROOT_ID, EXTERNAL),
            failed_to_load()
        ]
    );
}

/// A shipped pack loads the functional-test root.
#[test]
fn the_test_pack_s_root_loads_from_a_shipped_pack() {
    let text = fixture("test_pack/root/testpack_form.json");
    assert_eq!(
        loads(root_in(&text, &cx(E20, true)))
            .description
            .identifier
            .as_str(),
        "minecraft:test_form"
    );
}

/// An add-on's `minecraft:` style is refused as a root is.
#[test]
fn an_add_on_style_in_the_minecraft_namespace_is_refused() {
    let at = "minecraft:ui-style/description/identifier";
    let vanilla = style_json_at(
        r#""beta""#,
        "minecraft:style",
        r#""minecraft:form_label": {}"#,
    );
    let got = style_refused(&vanilla);
    assert_eq!(
        (got[0].0, got[0].1, got[0].2.as_str()),
        (Severity::Error, "ddui/external_namespace", at)
    );
    assert!(got[0].3.starts_with(EXTERNAL), "{got:?}");
}

/// A shipped style outside `minecraft` is refused as a root is.
#[test]
fn a_shipped_style_without_minecraft_is_refused() {
    let at = "minecraft:ui-style/description/identifier";
    let got = found(&rejects(style_in(
        &style_json(r#""minecraft:form_label": {}"#),
        &cx(E60, true),
    )));
    assert_eq!(
        (got[0].0, got[0].1, got[0].2.as_str()),
        (Severity::Error, "ddui/builtin_namespace", at)
    );
    assert!(got[0].3.starts_with(BUILTIN), "{got:?}");
}
