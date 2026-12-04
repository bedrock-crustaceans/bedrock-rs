//! The Molang of `sounds.json`: the variant keys of an entity compile against the client's
//! catalogue (`molang` feature).

#![cfg(feature = "molang")]

use std::sync::Arc;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::molang::MolangCheck;
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_family_sound_bindings::SoundBindings;

fn checked() -> LoadOptions {
    LoadOptions {
        molang: Some(Arc::new(MolangCheck::new())),
        ..LoadOptions::default()
    }
}

fn entity(name: &str, key: &str) -> String {
    format!(
        r#""{name}": {{"events": {{}}, "variants": {{"key": "{key}", "map": {{"v": {{"events": {{}}}}}}}}}}"#
    )
}

#[test]
fn a_pack_without_a_min_engine_version_stamps_minus_one() {
    // A stack never holds such a pack (its manifest is refused), so the copy is read as
    // the file of a pack whose context has no `min_engine_version`.
    let text = format!(
        r#"{{"entity_sounds": {{"entities": {{{}}}}}}}"#,
        entity("e", "query.is_baby ? 'a' : 'b'")
    );
    let mut cx = LoadContext::for_pack(
        &checked(),
        uuid::Uuid::from_u128(7),
        PackType::Resource,
        None,
        false,
    );
    cx.molang_version = bedrock_addon_core::molang::pack_molang_version(None);
    assert_eq!(cx.molang_version.0, -1);
    let document =
        SoundBindings::parse(&PackPath::new("sounds.json").unwrap(), text.as_bytes(), &cx)
            .expect("the file loads");
    let e = &document.entity_sounds.entities["e"];
    assert_eq!(e.molang_version, Some(-1));
    let lines: Vec<String> = document
        .diagnostics()
        .iter()
        // a kept error
        .filter(|d| d.code.id() == "core/invalid_molang" && d.severity == Severity::Error && d.kept)
        .map(ToString::to_string)
        .collect();
    assert!(
        lines.iter().any(|line| line.contains(
            "Failed to resolve query query.is_baby.  Either the query does not exist or it is not supported in this context."
        )),
        "{lines:#?}"
    );
    assert!(e.variants.as_ref().unwrap().key.is_some());
}
