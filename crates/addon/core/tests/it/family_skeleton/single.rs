//! `Single<Self>`: a one-version family with no `history` module, read and written as
//! `version_chain!`'s chain of one.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{Loaded, load};
use bedrock_addon_json::JsonSlice;

use super::common::*;

#[test]
fn single_has_one_version_and_no_beta() {
    use bedrock_addon_core::versioning::{Single, VersionChain};
    assert_eq!(
        <Single<single::GlintFamily> as VersionChain<single::GlintFamily>>::VERSIONS,
        <by_macro::History as VersionChain<by_macro::GlintChain>>::VERSIONS
    );
    const { assert!(!<Single<single::GlintFamily> as VersionChain<single::GlintFamily>>::HAS_BETA) };
}

#[test]
fn single_loads_every_document_as_a_generated_chain_of_one_does() {
    let cx = LoadContext::detached();
    for case in SINGLE_CASES {
        let generated = load::<by_macro::GlintChain>(JsonSlice::new(case), &cx);
        let single = load::<single::GlintFamily>(JsonSlice::new(case), &cx);
        let value = |loaded: Option<Glint>| loaded;
        assert_eq!(
            value(single.value.map(|v| match v {
                Loaded::Stable(glint) => glint,
                Loaded::Beta(_) => unreachable!("no beta struct"),
            })),
            value(generated.value.map(|v| match v {
                Loaded::Stable(glint) => glint,
                Loaded::Beta(_) => unreachable!("no beta struct"),
            })),
            "{case}"
        );
        assert_eq!(single.diagnostics, generated.diagnostics, "{case}");
        assert_eq!(single.version, generated.version, "{case}");
        assert_eq!(
            single.original_version, generated.original_version,
            "{case}"
        );
    }
}

/// The glint parsed as written on `Single`.
fn single_glint() -> bedrock_addon_core::versioning::Single<single::GlintFamily> {
    use bedrock_addon_core::versioning::parse_as_written;
    let parsed =
        parse_as_written::<single::GlintFamily>(JsonSlice::new(GLINT), &LoadContext::detached());
    parsed.value.expect("parses")
}

#[test]
fn single_parses_as_written_to_its_struct() {
    use bedrock_addon_core::versioning::Single;
    let value = single_glint();
    assert_eq!(value, Single(spark()));
    assert_eq!(value.clone().0, spark());
    assert_eq!(value.parsed_version(), FormatVersion::new(1, 0, 0));
}

#[test]
fn single_writes_its_document_as_a_generated_chain_of_one_does() {
    use bedrock_addon_core::versioning::parse_as_written;
    let generated =
        parse_as_written::<by_macro::GlintChain>(JsonSlice::new(GLINT), &LoadContext::detached())
            .value
            .expect("parses");
    assert_eq!(
        single_glint().to_json().unwrap(),
        generated.to_json().unwrap()
    );
}

/// The chain's own parse: by version, under the range model.
#[test]
fn single_s_chain_parses_a_payload_by_its_version() {
    use bedrock_addon_core::versioning::{Single, VersionChain};
    let cx = LoadContext::detached();
    let mut d = Diagnostics::default();
    let payload = r#"{"description": {"identifier": "demo:spark"}, "level": 3}"#;
    let by_version = <Single<single::GlintFamily> as VersionChain<single::GlintFamily>>::parse(
        JsonSlice::new(payload),
        FormatVersion::new(1, 0, 0),
        &cx,
        &mut d,
    );
    assert_eq!(by_version, Some(Single(spark())), "{d:?}");
}
