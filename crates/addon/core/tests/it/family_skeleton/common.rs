//! The toy families the skeleton tests share: the glint, a one-version family with no beta
//! struct, by `version_chain!` and on `Single`; the ember, a file kind with every default
//! overridden; the notes, a non-JSON file kind; and the packs of a stack.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::{Class, CodeDef, Diagnostic, Diagnostics, Kind};
use bedrock_addon_core::document::NoBeta;
use bedrock_addon_core::document::{
    CombineRule, Content, Document, JsonDefinition, JsonDocument, JsonPlaced, Notice, Origin,
    Placed, Rejected, default_path,
};
use bedrock_addon_core::id::{BlockId, kind};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::load::StackCx;
use bedrock_addon_core::load::StackPack;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::{PackOrigin, PackType};
use bedrock_addon_core::pack_identity::{PackRef, PackSide};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    Family, NoComponents, ParseCx, VersionStruct, Versioned, read_payload, write_payload,
};
use bedrock_addon_json::WriteStyle;
use bedrock_addon_json::{EncodeError, JsonSlice, Value};
use bedrock_addon_test_support::stack_pack;

/// `description` of a glint.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct GlintDescription {
    pub identifier: BlockId,
}

/// The one struct of the toy chain: `{ "description": {..}, "level": n }` at 1.0.0.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Glint {
    pub description: GlintDescription,
    pub level: u8,
}

impl Versioned for Glint {
    const VERSION: FormatVersion = FormatVersion::new(1, 0, 0);
}

impl VersionStruct for Glint {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read_payload(payload, cx, d)
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

/// The toy chain as a family writes one today, with `version_chain!`.
pub mod by_macro {
    use super::*;

    pub struct GlintChain;

    bedrock_addon_core::version_chain! {
        family = GlintChain;
        #[derive(Clone, Debug, PartialEq)]
        pub enum History {
            V1_0_0(Glint),
        }
    }

    impl Family for GlintChain {
        const NAME: &'static str = "glint";
        const PAYLOAD_KEY: &'static str = "demo:glint";
        const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
        type Latest = Glint;
        type Beta = NoBeta<kind::Block>;
        type Component = NoComponents;
        type History = History;
    }
}

pub const GLINT: &str = r#"{"format_version": "1.0.0", "demo:glint": {"description": {"identifier": "demo:spark"}, "level": 3}}"#;

pub fn spark() -> Glint {
    Glint {
        description: GlintDescription {
            identifier: BlockId::parse("demo:spark"),
        },
        level: 3,
    }
}

/// The newest struct of any family, written through the chain's own writer.
pub fn written_latest<F: Family>(value: &F::Latest) -> Value {
    value.write().unwrap()
}

/// The toy chain as a one-version family writes it with no `history` module: `Single<Self>`.
/// Everything but the chain is `by_macro::GlintChain`'s.
pub mod single {
    use super::*;
    use bedrock_addon_core::versioning::Single;

    pub struct GlintFamily;

    impl Family for GlintFamily {
        const NAME: &'static str = "glint";
        const PAYLOAD_KEY: &'static str = "demo:glint";
        const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
        type Latest = Glint;
        type Beta = NoBeta<kind::Block>;
        type Component = NoComponents;
        type History = Single<Self>;

        /// The closing line of a failed file, once.
        fn close(
            diagnostics: &mut Diagnostics,
            _: Option<JsonSlice<'_>>,
            path: &PackPath,
            failed: bool,
        ) {
            if failed {
                diagnostics.push(super::closing_line(path));
            }
        }
    }
}

/// The toy family's closing line of a failed file.
pub fn closing_line(path: &PackPath) -> Diagnostic {
    Diagnostic::error(GLINT_FAILED.with([path.as_str()]))
}

/// The toy family's closing line of a failed file, as the game words one.
pub static GLINT_FAILED: CodeDef<1> = CodeDef::new(
    "glint/failed",
    Kind::Closing,
    Class::Error,
    "glint {} failed",
)
.game("glint {} failed");

/// Documents the one-version chain must read as `version_chain!`'s chain of one does: a good
/// one, one below the floor, one without a version, a beta one, one whose payload fails.
pub const SINGLE_CASES: &[&str] = &[
    GLINT,
    r#"{"format_version": "0.9.0", "demo:glint": {"description": {"identifier": "demo:spark"}, "level": 3}}"#,
    r#"{"demo:glint": {"description": {"identifier": "demo:spark"}, "level": 3}}"#,
    r#"{"format_version": "beta", "demo:glint": {"description": {"identifier": "demo:spark"}, "level": 3}}"#,
    r#"{"format_version": "1.0.0", "demo:glint": {"description": {"identifier": "demo:spark"}, "level": "high"}}"#,
];

/// The whole of what the toy family states for its file kind.
impl JsonDocument for Glint {
    type Family = single::GlintFamily;
    const SIDES: &'static [PackSide] = &[PackSide::Resource];
}

impl JsonPlaced for Glint {
    fn place(&self) -> PackPath {
        default_path("glints", &self.description.identifier)
    }
}

impl JsonDefinition for Glint {
    type Kind = kind::Block;
    fn identifier(&self) -> &BlockId {
        &self.description.identifier
    }
    /// The glint loaded last wins, each replaced one noted (voxel shape's rule).
    fn combine_rule(_: &StackCx<'_>) -> CombineRule<Self> {
        CombineRule::LastLoadedWins {
            replaced: Some(Notice::shadowed()),
        }
    }
}

/// A file kind with every default overridden: written at the version it was read at, with a
/// root member after the payload, refusing a level of 0, named apart from its family. Shaped
/// like trade's tables, it has no path of its own (no `JsonPlaced`, so no `Placed`).
#[derive(Clone, Debug, PartialEq)]
pub struct Ember {
    pub heat: u8,
    /// The version the file was read at (not JSON).
    pub read_at: Option<FormatVersion>,
}

/// What `Ember` is read from and written as.
#[derive(Schema)]
pub struct EmberJson {
    pub heat: u8,
}

impl Versioned for Ember {
    const VERSION: FormatVersion = FormatVersion::new(1, 2, 0);
}

impl VersionStruct for Ember {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        let json: EmberJson = read_payload(payload, cx, d)?;
        Some(Ember {
            heat: json.heat,
            read_at: cx.written.version,
        })
    }
    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(&EmberJson { heat: self.heat })
    }
}

// No Molang field: the empty walk a `Single` family's struct needs.
bedrock_addon_core::impl_no_molang!(Ember);

pub struct EmberFamily;

impl Family for EmberFamily {
    const NAME: &'static str = "ember";
    const PAYLOAD_KEY: &'static str = "demo:ember";
    const FLOOR: FormatVersion = FormatVersion::new(1, 0, 0);
    type Latest = Ember;
    type Beta = NoBeta<kind::Block>;
    type Component = NoComponents;
    type History = bedrock_addon_core::versioning::Single<Self>;
}

impl JsonDocument for Ember {
    type Family = EmberFamily;
    const SIDES: &'static [PackSide] = &[PackSide::Behavior, PackSide::Resource];
    const NAME: &'static str = "ember settings";
    fn write_version(&self) -> FormatVersion {
        self.read_at.unwrap_or(<Self as Versioned>::VERSION)
    }
    fn write_root_members(&self, root: &mut bedrock_addon_json::UnknownMembers) {
        root.insert("demo:note".to_owned(), Value::from("kept"));
    }
    fn refuse_write(&self) -> Result<(), EncodeError> {
        if self.heat == 0 {
            return Err(EncodeError::NotRepresentable {
                at: bedrock_addon_json::JsonPath::new(),
                what: bedrock_addon_json::Unrepresentable::Unsupported,
            });
        }
        Ok(())
    }
}

/// A non-JSON file kind beside the blanket impls: its own `Content`, as lang has.
#[derive(Clone, Debug, PartialEq)]
pub struct Notes(pub String);

impl bedrock_addon_core::__private::Sealed for Notes {}

impl Content for Notes {
    const NAME: &'static str = "notes";
    const SIDES: &'static [PackSide] = &[PackSide::Resource];
    fn parse(path: &PackPath, bytes: &[u8], _: &LoadContext) -> Result<Document<Self>, Rejected> {
        let origin = Origin::file(PackRef::app_data(), PackSide::Resource, path.clone());
        Ok(bedrock_addon_core::document::unversioned::document(
            Notes(String::from_utf8_lossy(bytes).into_owned()),
            origin,
            Diagnostics::default(),
        ))
    }
    fn write_json(&self, out: &mut Vec<u8>, _: WriteStyle) -> Result<(), EncodeError> {
        out.extend_from_slice(self.0.as_bytes());
        Ok(())
    }
}

impl Placed for Notes {
    fn default_path(&self) -> PackPath {
        PackPath::from_static("notes.txt")
    }
}

pub fn glint_path() -> PackPath {
    PackPath::from_static("glints/demo/spark.json")
}

pub fn pack(index: usize) -> PackRef {
    stack_pack(index, PackType::Resource)
}

pub fn stack() -> Vec<StackPack> {
    (0..3)
        .map(|i| StackPack::new(pack(i), PackOrigin::Dev, LoadContext::detached()))
        .collect()
}
