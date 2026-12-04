//! Beta documents of a family with a beta struct: refused by the stable file kind, taken by a
//! registry, opened by a family that builds them its own way, and a family's own read.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Class, CodeDef, Diagnostic, Diagnostics, Kind};
use bedrock_addon_core::document::NoBeta;
use bedrock_addon_core::document::{
    Content, Definition, Document, JsonDefinition, JsonDocument, Origin, Rejected,
};
use bedrock_addon_core::document::{Contribution, Registry};
use bedrock_addon_core::id::{BlockId, kind};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::load::{CollectionLoader, Walk, WalkFile};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::PackSide;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{BETA_VERSION, BetaPermission};
use bedrock_addon_core::versioning::{
    Family, NoComponents, ParseCx, VersionStruct, Versioned, read_payload, write_payload,
};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

use super::common::*;

/// The toy family's line of each close, and whether the file failed.
static FLARE_CLOSED: CodeDef<2> = CodeDef::new(
    "flare/closed",
    Kind::Closing,
    Class::Lint,
    "flare {} closed, failed: {}",
)
.game("flare {} closed, failed: {}");

/// The stable struct of a toy family that also has a beta struct.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Flare {
    pub description: GlintDescription,
    pub level: u8,
}

impl Versioned for Flare {
    const VERSION: FormatVersion = FormatVersion::new(1, 0, 0);
}

impl VersionStruct for Flare {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read_payload(payload, cx, d)
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

/// The beta struct (`"format_version": "beta"`): another shape than the stable one.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct FlareBeta {
    pub description: GlintDescription,
    pub glow: bool,
}

impl Versioned for FlareBeta {
    const VERSION: FormatVersion = BETA_VERSION;
}

impl VersionStruct for FlareBeta {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read_payload(payload, cx, d)
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

impl bedrock_addon_core::__private::Sealed for FlareBeta {}

/// The beta definition, read from the same files as the stable one.
impl Definition for FlareBeta {
    type Kind = kind::Block;
    type File = Flare;
    type Beta = NoBeta<kind::Block>;
}

pub struct FlareFamily;

bedrock_addon_core::version_chain! {
    family = FlareFamily;
    #[derive(Clone, Debug, PartialEq)]
    pub enum FlareHistory {
        V1_0_0(Flare),
    }
    beta = Beta(FlareBeta);
}

impl Family for FlareFamily {
    const NAME: &'static str = "flare";
    const PAYLOAD_KEY: &'static str = "demo:flare";
    const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
    // Beta documents are allowed in every pack, so the toy needs no beta-enabled context.
    const BETA_PERMISSION: BetaPermission = BetaPermission::Always;
    type Latest = Flare;
    type Beta = FlareBeta;
    type Component = NoComponents;
    type History = FlareHistory;

    /// Records each close and whether the file failed, so a test sees how it was closed.
    fn close(
        diagnostics: &mut Diagnostics,
        _: Option<JsonSlice<'_>>,
        path: &PackPath,
        failed: bool,
    ) {
        diagnostics.push(Diagnostic::info(
            FLARE_CLOSED.with([path.as_str().to_owned(), failed.to_string()]),
        ));
    }
}

impl JsonDocument for Flare {
    type Family = FlareFamily;
    const SIDES: &'static [PackSide] = &[PackSide::Behavior];

    /// The generic read, then an identifier check of the family's own (as `feature_rules`
    /// has): a stable flare in the `minecraft` namespace outside a base-game pack is rejected.
    fn read(
        origin: Origin,
        bytes: &[u8],
        cx: &LoadContext,
    ) -> bedrock_addon_core::versioning::DocumentRead<FlareFamily> {
        use bedrock_addon_core::versioning::{DocumentRead, parse_document};
        match parse_document::<FlareFamily>(origin, bytes, cx) {
            DocumentRead::Stable(flare)
                if flare
                    .description
                    .identifier
                    .as_str()
                    .starts_with("minecraft:")
                    && !cx.is_base_game_pack =>
            {
                let mut diagnostics = flare.diagnostics().clone();
                diagnostics.push(Diagnostic::of(&core_codes::NAMESPACE_RULE));
                DocumentRead::Rejected(
                    Some(flare.description.identifier.to_string()),
                    Rejected::located(flare.origin().clone(), diagnostics),
                )
            }
            read => read,
        }
    }
}

impl JsonDefinition for Flare {
    type Kind = kind::Block;
    fn identifier(&self) -> &BlockId {
        &self.description.identifier
    }
}

const BETA_FLARE: &str = r#"{"format_version": "beta", "demo:flare": {"description": {"identifier": "demo:sun"}, "glow": true}}"#;

fn flare_path() -> PackPath {
    PackPath::from_static("flares/demo/sun.json")
}

/// The closes `FlareFamily::close` recorded, each as `failed: <bool>`.
fn closes(diagnostics: &Diagnostics) -> Vec<bool> {
    diagnostics
        .iter()
        .filter_map(|d| d.code.args_of(&FLARE_CLOSED).map(|args| args[1] == "true"))
        .collect()
}

#[test]
fn a_stable_json_document_refuses_a_beta_file_and_closes_it_failed() {
    let rejected = <Flare as Content>::parse(
        &flare_path(),
        BETA_FLARE.as_bytes(),
        &LoadContext::detached(),
    )
    .expect_err("the stable type reads no beta document");
    assert!(
        rejected
            .diagnostics
            .iter()
            .any(|d| d.code == core_codes::NO_PARSER_FOR_VERSION.with(["beta"])),
        "the beta refusal entity's own parse pushes: {:?}",
        rejected.diagnostics
    );
    assert_eq!(
        closes(&rejected.diagnostics),
        [true],
        "closed once, as failed"
    );
    for finding in &rejected.diagnostics {
        assert_eq!(finding.location.path, Some(flare_path()));
    }
}

#[test]
fn a_registry_takes_a_beta_file_as_a_beta_contribution_closed_as_loaded() {
    const FLARES: CollectionLoader<Registry<Flare>, Contribution<Flare>> =
        bedrock_addon_core::load::registry::<Flare>(Walk::json_tree_in(&["flares"]));
    let file = WalkFile {
        pack: pack(1),
        side: PackSide::Behavior,
        path: flare_path(),
        key: flare_path(),
        bytes: bytes::Bytes::from_static(BETA_FLARE.as_bytes()),
    };
    let contribution = (FLARES.parse)(&file, &LoadContext::detached());
    let Contribution::Beta(id, document) = contribution else {
        panic!("a beta contribution: {contribution:?}")
    };
    assert_eq!(id, BlockId::parse("demo:sun"));
    assert!(document.glow);
    assert_eq!(
        *document.origin(),
        Origin::file(pack(1), PackSide::Behavior, flare_path())
    );
    assert_eq!(
        closes(document.diagnostics()),
        [false],
        "closed once, as loaded"
    );
}

/// A beta document a family built its own way, opened with `OpenBeta::new`.
fn opened_beta() -> bedrock_addon_core::versioning::OpenBeta<FlareFamily> {
    use bedrock_addon_core::document::VersionInfo;
    use bedrock_addon_core::versioning::{BETA_VERSION, OpenBeta};
    let document = Document::new(
        FlareBeta {
            description: GlintDescription {
                identifier: BlockId::parse("demo:sun"),
            },
            glow: true,
        },
        Origin::file(pack(1), PackSide::Behavior, flare_path()),
        VersionInfo::new(None, true, BETA_VERSION, BETA_VERSION, false),
        Diagnostics::default(),
    );
    OpenBeta::<FlareFamily>::new(document)
}

/// Kept, a beta document a family built is closed once as loaded.
#[test]
fn a_kept_beta_document_a_family_built_closes_once_as_loaded() {
    let kept = opened_beta().keep();
    assert!(kept.glow);
    assert_eq!(
        closes(kept.diagnostics()),
        [false],
        "closed once, as loaded"
    );
}

/// Refused, a beta document a family built is closed once as failed with the beta refusal.
#[test]
fn a_refused_beta_document_a_family_built_closes_once_as_failed() {
    let refused = opened_beta().refuse();
    assert_eq!(
        closes(&refused.diagnostics),
        [true],
        "closed once, as failed"
    );
    assert!(
        refused
            .diagnostics
            .iter()
            .any(|d| d.code == core_codes::NO_PARSER_FOR_VERSION.with(["beta"]))
    );
    for finding in &refused.diagnostics {
        assert_eq!(finding.location.path, Some(flare_path()));
    }
}

const VANILLA_FLARE: &str = r#"{"format_version": "1.0.0", "demo:flare": {"description": {"identifier": "minecraft:sun"}, "level": 1}}"#;

fn is_namespace_rule(d: &Diagnostic) -> bool {
    d.code.id() == "core/namespace_rule"
}

#[test]
fn an_overridden_read_is_what_content_parse_reads() {
    let cx = LoadContext::detached();
    let rejected = <Flare as Content>::parse(&flare_path(), VANILLA_FLARE.as_bytes(), &cx)
        .expect_err("the family's identifier check");
    let found: Vec<_> = rejected
        .diagnostics
        .iter()
        .filter(|d| is_namespace_rule(d))
        .collect();
    assert_eq!(found.len(), 1, "{:?}", rejected.diagnostics);
    assert_eq!(found[0].location.path, Some(flare_path()));
}

/// A flare of another namespace passes the family's check.
#[test]
fn a_document_the_overridden_read_accepts_loads() {
    let cx = LoadContext::detached();
    let sun = BETA_FLARE
        .replace("beta", "1.0.0")
        .replace(r#""glow": true"#, r#""level": 2"#);
    let flare = <Flare as Content>::parse(&flare_path(), sun.as_bytes(), &cx).expect("loads");
    assert_eq!(flare.level, 2);
}

#[test]
fn an_overridden_read_is_what_a_registry_reads() {
    const FLARES: CollectionLoader<Registry<Flare>, Contribution<Flare>> =
        bedrock_addon_core::load::registry::<Flare>(Walk::json_tree_in(&["flares"]));
    let file = WalkFile {
        pack: pack(2),
        side: PackSide::Behavior,
        path: flare_path(),
        key: flare_path(),
        bytes: bytes::Bytes::from_static(VANILLA_FLARE.as_bytes()),
    };
    let contribution = (FLARES.parse)(&file, &LoadContext::detached());
    let Contribution::Rejected(id, rejected) = contribution else {
        panic!("the family's identifier check rejects it: {contribution:?}")
    };
    assert_eq!(id, Some(BlockId::parse("minecraft:sun")));
    assert_eq!(
        rejected.origin,
        Origin::file(pack(2), PackSide::Behavior, flare_path())
    );
    assert!(
        rejected.diagnostics.iter().any(is_namespace_rule),
        "{:?}",
        rejected.diagnostics
    );
}
