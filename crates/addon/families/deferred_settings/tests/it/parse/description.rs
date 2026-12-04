//! The `description` of the payloads that name their file: the identifier's namespace and an
//! empty identifier.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, ColorGradingSettings, CubemapSettings, LightingSettings, WaterSettings,
};

use crate::common::*;

/// The namespace note for every payload with a `description`: colour grading reads its
/// description with a reader of its own (its `identifier` is optional), the other four with
/// the shared one. The game accepts an identifier without a namespace; we say so with an
/// information.
#[test]
fn an_identifier_without_a_namespace_is_an_info_in_every_payload() {
    fn infos_of<T: Content + std::fmt::Debug>(
        version: &str,
        key: &str,
        identifier: &str,
    ) -> Vec<(&'static str, String, String)> {
        let document = loads::<T>(&doc(version, key, &named(identifier, "")));
        assert!(warnings(document.diagnostics()).is_empty(), "{key}");
        infos(document.diagnostics())
    }
    let note = |key: &str| {
        vec![finding(
            "core/namespace_rule",
            &format!("{key}/description/identifier"),
            "namespace rule failed",
        )]
    };
    assert_eq!(
        infos_of::<ColorGradingSettings>("1.21.90", GRADING, "plain"),
        note(GRADING)
    );
    assert_eq!(
        infos_of::<ColorGradingSettings>("1.21.40", GRADING, "plain"),
        note(GRADING)
    );
    assert_eq!(
        infos_of::<LightingSettings>("1.26.0", LIGHTING, "plain"),
        note(LIGHTING)
    );
    assert_eq!(
        infos_of::<WaterSettings>("1.26.20", WATER, "plain"),
        note(WATER)
    );
    assert_eq!(
        infos_of::<AtmosphereSettings>("1.26.20", ATMOSPHERE, "plain"),
        note(ATMOSPHERE)
    );
    assert_eq!(
        infos_of::<CubemapSettings>("1.21.130", CUBEMAP, "plain"),
        note(CUBEMAP)
    );
    // With a namespace none has anything to say.
    assert_eq!(
        infos_of::<ColorGradingSettings>("1.21.90", GRADING, "a:b"),
        []
    );
    assert_eq!(infos_of::<LightingSettings>("1.26.0", LIGHTING, "a:b"), []);
    assert_eq!(infos_of::<WaterSettings>("1.26.20", WATER, "a:b"), []);
    assert_eq!(
        infos_of::<AtmosphereSettings>("1.26.20", ATMOSPHERE, "a:b"),
        []
    );
    assert_eq!(infos_of::<CubemapSettings>("1.21.130", CUBEMAP, "a:b"), []);
}

#[test]
fn an_empty_identifier_names_nothing() {
    // The game keys the file by "", as it does a file without `description`, and takes no
    // default from it.
    let document = loads::<CubemapSettings>(&cubemap(&named("", r#""lighting": {}"#)));
    assert_eq!(
        document.description.as_ref().unwrap().identifier.as_str(),
        ""
    );
    // Both notes are ours: the empty name breaks the namespace rule and
    // names nothing.
    assert_eq!(
        infos(document.diagnostics()),
        [
            finding(
                "core/namespace_rule",
                "minecraft:cubemap_settings/description/identifier",
                "namespace rule failed"
            ),
            finding("core/missing_identifier", CUBEMAP, "no usable identifier")
        ]
    );
}
