//! Pass 1 over a document's Molang fields (the first of the two Molang passes): a toy version
//! struct read from text, walked through `MolangFields`; each field's reader check
//! and version source. Without the `molang` feature, `not_checked` stands in for the compile pass
//! not compiling.

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Location, Phase, Severity, codes};
use bedrock_addon_core::molang::{
    self, ExperimentMask, Molang, MolangContext, MolangFieldMut, MolangFieldSpec, MolangFields,
    MolangList, MolangSource, MolangVersion, MolangVersionSource, MolangVisitor, RawVersion,
    ReaderKind, SourceForm,
};
use bedrock_addon_core::schema::{Schema, read_value};
use bedrock_addon_core::version::{FormatVersionInput, MinEngineVersion, SemVersion};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::from_str_jsonc;
use indexmap::IndexMap;

const CONDITION: MolangFieldSpec = MolangFieldSpec::DEFAULT;
const SCRIPT: MolangFieldSpec = MolangFieldSpec {
    reader: ReaderKind::SchemaValidated,
    ..MolangFieldSpec::DEFAULT
};
const WEIGHT: MolangFieldSpec = MolangFieldSpec {
    reader: ReaderKind::SchemaValidated,
    version: MolangVersionSource::FormatVersion,
    ..MolangFieldSpec::DEFAULT
};
const DATA: MolangFieldSpec = MolangFieldSpec {
    reader: ReaderKind::ScalarOrArray,
    ..MolangFieldSpec::DEFAULT
};
const TAGS: MolangFieldSpec = MolangFieldSpec {
    version: MolangVersionSource::Constant(MolangVersion::V13),
    ..MolangFieldSpec::DEFAULT
};

#[derive(Debug, Schema)]
#[schema(molang_with = toy_event_molang)]
struct ToyEvent {
    condition: Molang,
}

/// `ToyEvent`'s Molang walk.
fn toy_event_molang(this: &mut ToyEvent, visitor: &mut MolangVisitor<'_>) {
    visitor.field("condition", &CONDITION, &mut this.condition);
}

#[derive(Debug, Schema)]
#[schema(molang_with = toy_document_molang)]
struct ToyDocument {
    condition: Molang,
    script: MolangSource,
    #[schema(default)]
    weights: Vec<Molang>,
    data: Option<MolangList>,
    #[schema(default)]
    events: IndexMap<String, ToyEvent>,
    tags: Option<MolangSource>,
}

/// `ToyDocument`'s Molang walk.
fn toy_document_molang(this: &mut ToyDocument, visitor: &mut MolangVisitor<'_>) {
    visitor.field("condition", &CONDITION, &mut this.condition);
    visitor.field("script", &SCRIPT, &mut this.script);
    visitor.field("weights", &WEIGHT, &mut this.weights);
    visitor.field("data", &DATA, &mut this.data);
    visitor.nested("events", &mut this.events);
    visitor.field("tags", &TAGS, &mut this.tags);
}

fn toy(json: &str) -> ToyDocument {
    read_value(&from_str_jsonc(json).expect("the toy document is JSON"))
        .expect("the toy document reads")
}

/// A pack at 1.18.20 (6) holding a document of `format_version` 1.20.40 (10).
fn context() -> MolangContext {
    MolangContext::new(
        Some(&MinEngineVersion {
            version: SemVersion::new(1, 18, 20),
        }),
        ExperimentMask::empty(),
        &FormatVersionInput::parse("1.20.40").unwrap(),
        None,
    )
}

fn base() -> Location {
    let mut path = JsonPath::new();
    path.push("minecraft:toy");
    Location::new(None, None, path, None)
}

const VALID: &str = r#"{
    "condition": "q.is_baby",
    "script": "v.x = 1;",
    "weights": [0.5, "v.w", true],
    "data": [1, "q.y", ["q.z"]],
    "events": {"a": {"condition": {"expression": "q.x", "version": 3}}, "b": {"condition": 2}},
    "tags": "q.any_tag('stone')"
}"#;

fn raw_versions(document: &mut ToyDocument) -> Vec<(String, Option<i16>)> {
    let mut versions = Vec::new();
    molang::visit_fields(document, &base().json_path, |field| {
        let path = field.path.to_string();
        let mut push = |source: &MolangSource| {
            versions.push((path.clone(), source.raw_version().map(i16::from)));
        };
        match field.value {
            MolangFieldMut::Value(value) => {
                if let Some(source) = value.source() {
                    push(source);
                }
            }
            MolangFieldMut::Source(source) => push(source),
            MolangFieldMut::List(list) => list_sources(list, &mut push),
        }
    });
    versions
}

fn list_sources(list: &MolangList, push: &mut impl FnMut(&MolangSource)) {
    match list {
        MolangList::One(value) => {
            if let Some(source) = value.source() {
                push(source);
            }
        }
        MolangList::Many(elements) => {
            for element in elements {
                list_sources(element, push);
            }
        }
    }
}

/// The valid toy document after pass 1, with what the pass told and counted.
fn after_pass_one() -> (ToyDocument, Diagnostics, molang::MolangPass) {
    let mut document = toy(VALID);
    let mut diagnostics = Diagnostics::default();
    let pass = molang::pass_one(&mut document, &context(), &base(), &mut diagnostics);
    (document, diagnostics, pass)
}

/// Pass 1 over valid fields tells nothing and counts every expression.
#[test]
fn pass_one_counts_every_expression_of_valid_fields_and_tells_nothing() {
    let (_, diagnostics, pass) = after_pass_one();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert_eq!(pass.failed, 0);
    assert_eq!(pass.sources, 7);
}

/// After the load, no expression is without a version, each from its field's source.
#[test]
fn pass_one_gives_every_expression_its_fields_version() {
    // The typed read has no load context: every string form arrives without a version.
    assert!(
        raw_versions(&mut toy(VALID))
            .iter()
            .any(|(_, version)| version.is_none())
    );
    let (mut document, _, _) = after_pass_one();
    let versions = raw_versions(&mut document);
    let expected: Vec<(String, Option<i16>)> = [
        ("minecraft:toy/condition", 6),
        ("minecraft:toy/script", 6),
        ("minecraft:toy/weights/1", 10),
        ("minecraft:toy/data", 6),
        ("minecraft:toy/data", 6),
        ("minecraft:toy/events/a/condition", 3),
        ("minecraft:toy/tags", 13),
    ]
    .into_iter()
    .map(|(path, version)| (path.to_owned(), Some(version)))
    .collect();
    assert_eq!(versions, expected);
    assert!(versions.iter().all(|(_, version)| version.is_some()));
}

#[test]
fn an_object_form_keeps_its_own_version_through_pass_one() {
    let (document, _, _) = after_pass_one();
    assert_eq!(
        document.events["a"].condition.source().unwrap().form(),
        SourceForm::Object {
            version: RawVersion(3)
        }
    );
}

/// A shape the typed read accepts but the field's reader refuses is `InvalidType` at the field's
/// path, at error level, in the parse phase: a bool in a strict versioned field, the object form in
/// a string-only field.
/// A toy document with three fields their readers refuse and one that passes, after pass 1.
fn refused_after_pass_one() -> (ToyDocument, Diagnostics, molang::MolangPass) {
    let mut document = toy(r#"{
        "condition": true,
        "script": {"expression": "v.x", "version": 6},
        "events": {"a": {"condition": "q.x"}, "b": {"condition": false}}
    }"#);
    let mut diagnostics = Diagnostics::default();
    let pass = molang::pass_one(&mut document, &context(), &base(), &mut diagnostics);
    (document, diagnostics, pass)
}

#[test]
fn pass_one_reports_a_field_its_reader_refuses() {
    let (_, diagnostics, pass) = refused_after_pass_one();
    assert_eq!(pass.failed, 3);
    let found: Vec<(String, &Code, Severity, Phase)> = diagnostics
        .iter()
        .map(|d| {
            (
                d.location.json_path.to_string(),
                &d.code,
                d.severity,
                d.phase,
            )
        })
        .collect();
    let invalid_type = Code::from(&codes::INVALID_TYPE);
    let expected: Vec<(String, &Code, Severity, Phase)> = [
        "minecraft:toy/condition",
        "minecraft:toy/script",
        "minecraft:toy/events/b/condition",
    ]
    .into_iter()
    .map(|path| {
        (
            path.to_owned(),
            &invalid_type,
            Severity::Error,
            Phase::Parse,
        )
    })
    .collect();
    assert_eq!(found, expected);
}

/// The fields that passed beside refused ones still got their version.
#[test]
fn pass_one_versions_the_fields_that_pass_beside_refused_ones() {
    let (document, _, _) = refused_after_pass_one();
    assert_eq!(
        document.events["a"]
            .condition
            .source()
            .unwrap()
            .raw_version(),
        Some(RawVersion(6))
    );
}

/// `ReprError::NumberOutOfRange` is `InvalidValue`: the typed read never produces such a constant,
/// but a value built by hand can hold one.
#[test]
fn a_number_out_of_range_is_invalid_value() {
    let mut document = toy(r#"{"condition": 1, "script": "1"}"#);
    document.condition = Molang::Const(f32::INFINITY);
    let mut diagnostics = Diagnostics::default();
    molang::pass_one(&mut document, &context(), &base(), &mut diagnostics);
    let found: Vec<(&Code, String)> = diagnostics
        .iter()
        .map(|d| (&d.code, d.location.json_path.to_string()))
        .collect();
    assert_eq!(
        found,
        [(
            &Code::from(&codes::INVALID_VALUE),
            "minecraft:toy/condition".to_owned()
        )]
    );
}

/// Without the compile pass a document that holds expressions gets one
/// `MolangNotChecked` info naming how many.
#[test]
fn not_checked_names_the_number_of_expressions() {
    let mut document = toy(VALID);
    let mut diagnostics = Diagnostics::default();
    molang::pass_one(&mut document, &context(), &base(), &mut diagnostics);
    assert_eq!(
        molang::not_checked(&mut document, &base(), &mut diagnostics),
        7
    );
    let [finding] = diagnostics.iter().collect::<Vec<_>>()[..] else {
        panic!("one finding: {diagnostics:?}");
    };
    assert_eq!(
        finding.code,
        codes::MOLANG_NOT_CHECKED.with([7.to_string()])
    );
    assert_eq!(finding.severity, Severity::Info);
    assert_eq!(finding.location, base());
}

/// A document whose Molang fields hold only constants needs no check and gets no finding.
#[test]
fn not_checked_is_silent_without_expressions() {
    #[derive(Debug, Schema)]
    #[schema(molang_with = only_constants_molang)]
    struct OnlyConstants {
        values: Vec<Molang>,
    }
    /// `OnlyConstants`'s Molang walk.
    fn only_constants_molang(this: &mut OnlyConstants, visitor: &mut MolangVisitor<'_>) {
        visitor.field("values", &CONDITION, &mut this.values);
    }
    let mut document: OnlyConstants =
        read_value(&from_str_jsonc(r#"{"values": [1, 2.5, false]}"#).unwrap()).unwrap();
    let mut diagnostics = Diagnostics::default();
    assert_eq!(
        molang::not_checked(&mut document, &base(), &mut diagnostics),
        0
    );
    assert!(diagnostics.is_empty());
}

/// Pass 1 never compiles, so an invalid expression loads with no
/// `InvalidMolang`; without the compile pass the document only gets its `MolangNotChecked`.
#[test]
fn an_invalid_expression_loads_unchecked_without_the_compile_pass() {
    let mut document = toy(r#"{"condition": "1 +* ((", "script": "v.x = ;"}"#);
    let mut diagnostics = Diagnostics::default();
    let pass = molang::pass_one(&mut document, &context(), &base(), &mut diagnostics);
    assert_eq!(pass.failed, 0);
    molang::not_checked(&mut document, &base(), &mut diagnostics);
    let codes: Vec<&Code> = diagnostics.iter().map(|d| &d.code).collect();
    assert_eq!(codes, [&codes::MOLANG_NOT_CHECKED.with([2.to_string()])]);
}

/// A field walked with `field_default` takes the walk's default spec: the one
/// `visit_fields_under` names, `MolangFieldSpec::DEFAULT` under `visit_fields`.
#[test]
fn field_default_takes_the_walks_default_spec() {
    struct Plain {
        cond: Option<Molang>,
    }
    impl MolangFields for Plain {
        fn visit_molang(&mut self, visitor: &mut MolangVisitor<'_>) {
            visitor.field_default("cond", &mut self.cond);
        }
    }
    let mut plain = Plain {
        cond: Some(Molang::Const(1.0)),
    };
    let mut specs = Vec::new();
    molang::visit_fields_under(&mut plain, &JsonPath::new(), &TAGS, |field| {
        specs.push((field.path.to_string(), *field.spec));
    });
    molang::visit_fields(&mut plain, &JsonPath::new(), |field| {
        specs.push((field.path.to_string(), *field.spec));
    });
    assert_eq!(
        specs,
        [
            ("cond".to_owned(), TAGS),
            ("cond".to_owned(), MolangFieldSpec::DEFAULT)
        ]
    );
}
