//! `Document<T>` and its provenance: the value it reads through to, its origin, its version
//! information and its findings, and `Rejected`.

use bedrock_addon_core::diagnostic::{
    Code, Diagnostic, Diagnostics, Location, Phase, Severity, codes,
};
use bedrock_addon_core::document::{Document, Origin, VersionInfo};
use bedrock_addon_core::pack_identity::{PackIdVersion, PackPath, PackRef, PackSide, PackType};
use bedrock_addon_core::version::{FormatVersion, SemVersion};
use bedrock_addon_json::JsonPath;
use uuid::Uuid;

fn ruby_pack() -> PackRef {
    PackRef::new(
        0,
        PackIdVersion::new(
            Uuid::from_u128(7),
            SemVersion::new(1, 0, 0),
            PackType::Behavior,
        ),
        "Ruby Pack",
    )
}

fn ruby_origin() -> Origin {
    Origin::new(
        ruby_pack(),
        PackSide::Behavior,
        PackPath::from_static("blocks/ruby.json"),
        None,
        Vec::new(),
    )
}

fn version_1_21_60() -> VersionInfo {
    VersionInfo::new(
        Some(FormatVersion::new(1, 21, 60)),
        false,
        FormatVersion::new(1, 21, 60),
        FormatVersion::new(1, 21, 60),
        true,
    )
}

fn a_warning() -> Diagnostics {
    let mut diagnostics = Diagnostics::default();
    diagnostics.push(Diagnostic::new(
        Code::from(&codes::SHADOWED_DEFINITION),
        Severity::Warning,
        Phase::Validate,
        Location::new(None, None, JsonPath::new(), None),
    ));
    diagnostics
}

/// A root type of the test: a block with a public field.
#[derive(Clone, Debug, PartialEq)]
struct Ruby {
    identifier: &'static str,
    light: u8,
}

fn ruby_document() -> Document<Ruby> {
    Document::new(
        Ruby {
            identifier: "demo:ruby",
            light: 15,
        },
        ruby_origin(),
        version_1_21_60(),
        a_warning(),
    )
}

#[test]
fn a_document_reads_through_to_its_value() {
    let document = ruby_document();
    assert_eq!(document.identifier, "demo:ruby");
    assert_eq!(document.light, 15);
    assert_eq!(document.value().light, 15);
}

#[test]
fn a_mapped_document_keeps_its_provenance() {
    let mapped = ruby_document().map(|ruby| u32::from(ruby.light) * 2);
    assert_eq!(*mapped, 30);
    assert_eq!(mapped.origin(), &ruby_origin());
    assert_eq!(mapped.diagnostics().len(), 1);
    assert_eq!(mapped.into_value(), 30);
}
