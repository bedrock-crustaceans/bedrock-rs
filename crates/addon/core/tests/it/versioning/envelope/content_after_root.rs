//! Content after the root value: what the game's jsoncpp reader skips past with an information,
//! and what a Minecraft Document refuses.

use bedrock_addon_core::diagnostic::{Severity, codes};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::Loaded;

use crate::versioning::common::{
    TOY_1_2_0, codes, load_toy, load_with, the_only_error, under_span,
};
use crate::versioning::toy_variants::{Document, JsonCppToy};

/// The game's jsoncpp reader stops at the end of the root value: the document loads as if nothing
/// followed, with one information of the crate's own on what follows, whatever that is.
#[test]
fn content_after_the_root_value_loads_with_one_information_at_its_span() {
    for tail in ["garbage", "é", "{}", "}", r#""\é""#, "/* c */ x // y"] {
        let text = format!("{TOY_1_2_0}\n {tail} \n");
        let outcome = load_toy(&text);
        assert!(
            matches!(outcome.value, Some(Loaded::Stable(_))),
            "`{tail}`: {:?}",
            outcome.diagnostics
        );
        let found: Vec<_> = outcome.diagnostics.iter().collect();
        assert_eq!(found.len(), 1, "`{tail}`: {found:?}");
        assert_eq!(
            found[0].code,
            codes::SYNTAX.with(["content after the JSON value is ignored"]),
            "{:?}",
            found[0].code
        );
        assert_eq!(found[0].severity, Severity::Info);
        assert!(found[0].location.json_path.is_empty());
        let span = found[0].location.span.expect("a span");
        let content = tail.trim_start_matches("/* c */ ");
        assert_eq!(under_span(&text, span), content);
    }
}

/// White space and comments after the root are no content.
#[test]
fn comments_after_the_root_value_are_not_content() {
    let outcome = load_toy(&format!("{TOY_1_2_0}\n// done\n/* really */\n"));
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
}

/// A document whose JSON is cut short fails for that alone; it is not also told of content after
/// its root.
#[test]
fn a_cut_document_is_not_also_told_of_content_after_its_root() {
    let cut = load_toy(r#"{"format_version": "1.2.0", "minecraft:toy": {"#);
    assert_eq!(cut.diagnostics.len(), 1, "{:?}", cut.diagnostics);
    assert!(the_only_error(&cut).is(&codes::DOCUMENT_JSON));
}

/// A document that fails for another reason, its JSON whole, is still told of content after its
/// root.
#[test]
fn a_whole_document_that_fails_is_still_told_of_content_after_its_root() {
    let third = load_toy(r#"{"format_version": "1.2.0", "minecraft:toy": 1} x"#);
    assert!(third.value.is_none());
    let told: Vec<_> = third
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Info)
        .map(|d| &d.code)
        .collect();
    assert_eq!(
        told,
        [&codes::SYNTAX.with(["content after the JSON value is ignored"])],
        "{:?}",
        third.diagnostics
    );
}

/// A `JsonCpp` family reads content after the root as the toy does: one information.
#[test]
fn content_after_the_root_value_of_a_json_cpp_family_is_an_information() {
    let outcome = load_with::<JsonCppToy>(&format!("{TOY_1_2_0} x"), &LoadContext::detached());
    assert!(matches!(outcome.value, Some(Loaded::Stable(_))));
    assert_eq!(
        codes(&outcome)
            .iter()
            .map(|(_, severity)| *severity)
            .collect::<Vec<_>>(),
        [Severity::Info]
    );
}

/// A Minecraft Document is parsed with `RapidJSON` (iterative, with comments and trailing commas,
/// and without stopping once the root is done), so content after the root is a parse error
/// and the document is refused with "Failed to parse the Minecraft Document JSON: The
/// document root must not be followed by other values."
#[test]
fn content_after_the_root_value_refuses_a_minecraft_document() {
    for tail in ["garbage", "{}", "/* c */ x"] {
        let text = format!("{TOY_1_2_0}\n {tail} \n");
        let outcome = load_with::<Document>(&text, &LoadContext::detached());
        let code = the_only_error(&outcome);
        assert_eq!(
            code,
            codes::DOCUMENT_JSON.with(["The document root must not be followed by other values."]),
            "`{tail}`: {code:?}"
        );
        let error = outcome
            .diagnostics
            .iter()
            .find(|d| d.severity == Severity::Error)
            .unwrap();
        assert!(!error.kept, "the document is refused");
        let span = error.location.span.expect("a span");
        let content = tail.trim_start_matches("/* c */ ");
        assert_eq!(under_span(&text, span), content);
    }
}
