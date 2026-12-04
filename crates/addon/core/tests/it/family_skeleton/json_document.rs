//! `JsonDocument` and `JsonDefinition`: the blanket `Content`, `Placed` and `Definition` a
//! file kind gets from them, beside hand impls, and the defaults a file kind overrides.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::NoBeta;
use bedrock_addon_core::document::{
    Content, Definition, Document, JsonContent, JsonDefinition, JsonDocument, Origin, Placed,
};
use bedrock_addon_core::id::Id;
use bedrock_addon_core::id::kind;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::{PackRef, PackSide};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    Family, NoComponents, ParseCx, VersionStruct, Versioned, read_payload, write_payload,
};
use bedrock_addon_json::WriteStyle;
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

use super::common::*;

/// An entry of a multi-definition file beside the blanket impls: a hand `Definition` whose file
/// is a `JsonDocument`.
pub struct Entry;

impl bedrock_addon_core::__private::Sealed for Entry {}

impl Definition for Entry {
    type Kind = kind::Block;
    type File = Glint;
    type Beta = NoBeta<kind::Block>;
}

/// `D` is a definition of blocks in its own file, without a beta struct.
fn a_block_definition_of_its_own_file<
    D: Definition<Kind = kind::Block, File = D, Beta = NoBeta<kind::Block>>,
>() {
}

/// `C` is a file kind, whether placed or not.
fn content<C: Content>() {}

/// Whether `T` is `Placed`, by autoref specialisation: the inherent-like method on `&Probe<T>`
/// for a placed `T` is found before the fallback on `Probe<T>`.
struct Probe<T>(std::marker::PhantomData<T>);

trait IsPlaced {
    fn placed(&self) -> bool;
}

impl<T: Placed> IsPlaced for &Probe<T> {
    fn placed(&self) -> bool {
        true
    }
}

trait NotPlaced {
    fn placed(&self) -> bool;
}

impl<T> NotPlaced for Probe<T> {
    fn placed(&self) -> bool {
        false
    }
}

#[test]
#[allow(
    clippy::needless_borrow,
    reason = "the probe needs both borrows to try the placed impl first"
)]
fn a_json_document_is_placed_only_when_it_is_json_placed() {
    content::<Ember>();
    assert!((&&Probe::<Glint>(std::marker::PhantomData)).placed());
    assert!(!(&&Probe::<Ember>(std::marker::PhantomData)).placed());
}

#[test]
fn a_json_definition_is_a_definition_of_its_own_file() {
    a_block_definition_of_its_own_file::<Glint>();
}

/// A file kind is named after its family unless it names itself, and is on the sides it states.
#[test]
fn a_json_document_s_content_is_named_after_its_family_unless_it_names_itself() {
    assert_eq!(<Glint as Content>::NAME, "glint", "the family's name");
    assert_eq!(<Glint as Content>::SIDES, [PackSide::Resource]);
    assert_eq!(<Ember as Content>::NAME, "ember settings");
}

/// The hand impls beside the blanket ones are unchanged.
#[test]
fn a_hand_content_impl_beside_the_blanket_ones_is_its_own() {
    assert_eq!(<Notes as Content>::NAME, "notes");
    assert_eq!(Notes(String::new()).default_path().as_str(), "notes.txt");
}

#[test]
fn a_hand_definition_names_a_json_document_as_its_file() {
    assert!(std::any::type_name::<<Entry as Definition>::File>().ends_with("Glint"));
}

#[test]
fn a_json_document_parses_a_file_read_on_its_own_through_its_chain() {
    let document =
        <Glint as Content>::parse(&glint_path(), GLINT.as_bytes(), &LoadContext::detached())
            .expect("loads");
    assert_eq!(*document.value(), spark());
    assert_eq!(
        *document.origin(),
        Origin::file(PackRef::app_data(), PackSide::Resource, glint_path())
    );
    assert_eq!(document.version().effective, FormatVersion::new(1, 0, 0));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
}

#[test]
fn a_json_document_that_fails_is_rejected_in_its_file_and_closed_once() {
    let cx = LoadContext::detached();
    let bad = SINGLE_CASES[4];
    let rejected =
        <Glint as Content>::parse(&glint_path(), bad.as_bytes(), &cx).expect_err("level is no u8");
    assert_eq!(rejected.origin.path, glint_path());
    let closing: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter(|d| **d == closing_line(&glint_path()).in_file(&rejected.origin))
        .collect();
    assert_eq!(closing.len(), 1, "{:?}", rejected.diagnostics);
    for finding in &rejected.diagnostics {
        assert_eq!(finding.location.path, Some(glint_path()));
        assert_eq!(finding.location.pack, Some(PackRef::app_data()));
    }
}

/// Bytes that are no text: the malformed finding, then the close.
#[test]
fn a_json_document_of_bytes_that_are_no_text_is_malformed_then_closed() {
    let cx = LoadContext::detached();
    let unreadable =
        <Glint as Content>::parse(&glint_path(), &[0xff, 0xfe, 0x00], &cx).expect_err("no text");
    let codes: Vec<_> = unreadable.diagnostics.iter().map(|d| &d.code).collect();
    assert!(
        matches!(
            codes
                .iter()
                .map(|code| code.id())
                .collect::<Vec<_>>()
                .as_slice(),
            ["core/syntax", "glint/failed"]
        ),
        "{codes:?}"
    );
}

#[test]
fn a_json_document_writes_the_family_envelope_at_its_newest_version() {
    let written = spark().to_json().unwrap();
    let generated = parse_as_written_glint().value().to_json().unwrap();
    assert_eq!(written, generated);
}

/// `write_document` of `JsonContent` is the same text as `to_json`.
#[test]
fn write_document_of_a_json_document_is_its_json_text() {
    let written = spark().to_json().unwrap();
    let mut out = Vec::new();
    spark()
        .write_document(&mut out, WriteStyle::default())
        .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), written);
}

#[test]
fn a_json_placed_document_s_default_path_is_its_place() {
    assert_eq!(spark().default_path().as_str(), "glints/demo/spark.json");
}

/// An ember at 1.1.0 read on its own.
fn ember_at_1_1_0() -> Document<Ember> {
    let text = r#"{"format_version": "1.1.0", "demo:ember": {"heat": 4}}"#;
    <Ember as Content>::parse(
        &PackPath::from_static("embers.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("loads")
}

/// A file read on its own is on the first of its file kind's sides.
#[test]
fn a_json_document_read_on_its_own_is_on_its_first_side() {
    assert_eq!(
        ember_at_1_1_0().origin().side,
        PackSide::Behavior,
        "the first side"
    );
}

/// The version it writes at and the root members it adds are the file kind's own.
#[test]
fn a_json_document_writes_through_its_overrides() {
    let ember = ember_at_1_1_0();
    let compact: String = ember.to_json().unwrap().split_whitespace().collect();
    assert_eq!(
        compact,
        r#"{"format_version":"1.1.0","demo:ember":{"heat":4},"demo:note":"kept"}"#
    );
}

#[test]
fn a_json_document_refuses_a_write_its_own_check_refuses() {
    let cold = Ember {
        heat: 0,
        read_at: None,
    };
    assert!(matches!(
        cold.to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
}

/// A file kind that picks its format on write, as block and item do: a hot cinder is
/// written as the older document `{"format_version": "0.9.0", "demo:cinder": {"glow": n}}`,
/// whose payload is not the struct's; any other through the family's envelope.
#[derive(Clone, Debug, PartialEq)]
pub struct Cinder {
    pub heat: u8,
}

impl Versioned for Cinder {
    const VERSION: FormatVersion = FormatVersion::new(1, 0, 0);
}

impl VersionStruct for Cinder {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        let json: EmberJson = read_payload(payload, cx, d)?;
        Some(Cinder { heat: json.heat })
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(&EmberJson { heat: self.heat })
    }
}

bedrock_addon_core::impl_no_molang!(Cinder);

pub struct CinderFamily;

impl Family for CinderFamily {
    const NAME: &'static str = "cinder";
    const PAYLOAD_KEY: &'static str = "demo:cinder";
    const FLOOR: FormatVersion = FormatVersion::new(0, 9, 0);
    type Latest = Cinder;
    type Beta = NoBeta<kind::Block>;
    type Component = NoComponents;
    type History = bedrock_addon_core::versioning::Single<Self>;
}

impl JsonDocument for Cinder {
    type Family = CinderFamily;
    const SIDES: &'static [PackSide] = &[PackSide::Behavior];
    fn write_root(&self) -> Result<Value, EncodeError> {
        use bedrock_addon_core::versioning::write_envelope;
        let extras = bedrock_addon_json::UnknownMembers::default();
        if self.heat > 9 {
            let older: Value =
                bedrock_addon_json::from_str_jsonc(&format!(r#"{{"glow": {}}}"#, self.heat))
                    .unwrap();
            return Ok(write_envelope::<CinderFamily>(
                FormatVersion::new(0, 9, 0),
                older,
                &extras,
            ));
        }
        Ok(write_envelope::<CinderFamily>(
            <Self as Versioned>::VERSION,
            self.write()?,
            &extras,
        ))
    }
}

#[test]
fn a_json_document_that_picks_its_format_writes_its_own_root() {
    let compact = |cinder: Cinder| -> String {
        let mut out = Vec::new();
        cinder.write_json(&mut out, WriteStyle::default()).unwrap();
        String::from_utf8(out).unwrap().split_whitespace().collect()
    };
    assert_eq!(
        compact(Cinder { heat: 4 }),
        r#"{"format_version":"1.0.0","demo:cinder":{"heat":4}}"#
    );
    assert_eq!(
        compact(Cinder { heat: 12 }),
        r#"{"format_version":"0.9.0","demo:cinder":{"glow":12}}"#
    );
}

fn parse_as_written_glint() -> Document<bedrock_addon_core::versioning::Single<single::GlintFamily>>
{
    Glint::parse_as_written(&glint_path(), GLINT.as_bytes(), &LoadContext::detached())
        .expect("parses")
}

#[test]
fn a_json_document_parses_as_written_without_upgrading() {
    let document = parse_as_written_glint();
    assert_eq!(document.value().0, spark());
    assert_eq!(
        *document.origin(),
        Origin::file(PackRef::app_data(), PackSide::Resource, glint_path())
    );
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_json_document_refused_as_written_is_closed_once() {
    let rejected = Glint::parse_as_written(
        &glint_path(),
        SINGLE_CASES[4].as_bytes(),
        &LoadContext::detached(),
    )
    .expect_err("level is no u8");
    let closings = rejected
        .diagnostics
        .iter()
        .filter(|d| d.code.id() == "glint/failed")
        .count();
    assert_eq!(closings, 1, "closed once");
}

#[test]
fn the_identifier_of_a_json_definition_is_its_own() {
    let glint = spark();
    let id: &Id<<Glint as Definition>::Kind> = glint.identifier();
    assert_eq!(id.as_str(), "demo:spark");
}
