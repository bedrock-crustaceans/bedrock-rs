//! The client-biome document as written in older format versions, and the steps that upgrade
//! it to [`super::BiomeClient`].
//!
//! The chain is `v1_21_40 → v1_21_70 → v1_21_90 → v1_21_100 → v1_21_110 → v1_21_120 →
//! v1_21_130`; each `vX_Y_Z::BiomeClient` parses `[X.Y.Z, next)` and its `Upgrade` impl is that
//! version's step. A document from 1.21.130 up to the engine version parses as
//! [`super::BiomeClient`]; `"format_version": "beta"` parses as [`super::Beta`] and is never
//! upgraded. Below 1.21.40 a document is not loaded.
//!
//! Every step compares the document's own `format_version`, not the struct's: a 1.21.40
//! document gets the components each later format expected its author to write. An inserted
//! component is reported as `SynthesizedComponent`.

pub mod v1_21_100;
pub mod v1_21_110;
pub mod v1_21_120;
pub mod v1_21_40;
pub mod v1_21_70;
pub mod v1_21_90;

use super::component::BiomeClientComponent;
use super::read::PAYLOAD_KEY;
use super::{Beta, BiomeClient};
use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::document::{
    Component, ComponentMap, ComponentRef, ComponentSet, Document, Rejected,
};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::{MolangFields, MolangVisitor};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{LegacyPayload, ParseCx, UpgradeCx, ops};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

use crate::read::{ComponentEra, Root, read_as, strict};
use crate::write::{document, object};

use v1_21_40::Component as OlderComponent;

/// The client-biome family of the version-chain machinery (hidden: only the loaders name it).
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct BiomeClientFamily;

bedrock_addon_core::version_chain! {
    family = BiomeClientFamily;
    /// A client-biome document parsed by the struct its `format_version` selects, not upgraded.
    #[derive(Clone, Debug, PartialEq)]
    pub enum BiomeClientHistory {
        /// Format 1.21.40: the first format, read from the whole document.
        V1_21_40(v1_21_40::BiomeClient),
        /// Format 1.21.70.
        V1_21_70(v1_21_70::BiomeClient),
        /// Format 1.21.90.
        V1_21_90(v1_21_90::BiomeClient),
        /// Format 1.21.100.
        V1_21_100(v1_21_100::BiomeClient),
        /// Format 1.21.110.
        V1_21_110(v1_21_110::BiomeClient),
        /// Format 1.21.120: the last format read from the whole document.
        V1_21_120(v1_21_120::BiomeClient),
        /// Format 1.21.130 and later: the newest document.
        V1_21_130(BiomeClient),
    }
    beta = /// `"format_version": "beta"`.
    Beta(Beta);
}

// The newest struct and the beta struct have no Molang field either (the older ones' impl is
// their payload's).
bedrock_addon_core::impl_no_molang!(BiomeClient, Beta);

/// Runs the remaining upgrade steps of a document [`BiomeClient::parse_as_written`] gave: the
/// same result [`BiomeClient::parse`](bedrock_addon_core::document::Content::parse) gives for its file. A
/// beta document is rejected here (it is a [`Beta`]).
///
/// # Errors
///
/// Returns [`Rejected`](bedrock_addon_core::document::Rejected) when the upgrade step, or the
/// checks that follow it, find an error that stops the document from loading, including a beta
/// document.
pub fn upgrade(
    document: Document<BiomeClientHistory>,
    cx: &LoadContext,
) -> Result<Document<BiomeClient>, Rejected> {
    crate::upgrade_document(document, cx)
}

/// A client-biome document of a format below 1.21.130: the whole document, with the components
/// of the set `S` of its era. Each struct is `Legacy<BiomeClientPayload<S>, ..>` at its format.
#[derive(Clone, Debug, PartialEq)]
pub struct BiomeClientPayload<S: ComponentSet> {
    /// The document's `format_version`, as written (JSON `format_version`, a string).
    pub format_version: String,
    /// The biome's name (JSON `minecraft:client_biome/description`).
    pub description: crate::Description,
    /// The components (JSON `minecraft:client_biome/components`).
    pub components: ComponentMap<S>,
}

/// The components of the older formats have no Molang field.
impl<S: ComponentSet> MolangFields for BiomeClientPayload<S> {
    fn visit_molang(&mut self, _: &mut MolangVisitor<'_>) {}
}

/// Each older struct reads the whole document, envelope included, in one strict struct.
impl<S: ComponentEra> LegacyPayload for BiomeClientPayload<S> {
    fn parse(
        document: JsonSlice<'_>,
        version: FormatVersion,
        cx: &ParseCx<'_>,
        d: &mut Diagnostics,
    ) -> Option<Self> {
        let read = strict(cx, d, |d| read_as::<Root>(document, version, cx, d))?;
        Some(Self {
            format_version: read.format_version,
            description: read.biome_client.description,
            components: S::from_read(read.biome_client.components),
        })
    }

    fn write(&self, _: FormatVersion) -> Result<Value, EncodeError> {
        let payload = object(&self.description, &self.components)?;
        Ok(document(&self.format_version, payload.into()))
    }
}

/// The path of the component `name` in a client-biome file.
fn component_path(name: &str) -> JsonPath {
    JsonPath::of_keys([PAYLOAD_KEY, "components", name])
}

/// An info finding of a step about the component `name` (vanilla is silent).
fn note(cx: &mut UpgradeCx<'_>, code: Code, at: JsonPath) {
    ops::note(cx.diagnostics, code, at);
}

/// The key of a map entry.
fn entry_name<'a, C>(entry: &ComponentRef<'a, C>) -> &'a str {
    match *entry {
        ComponentRef::Typed { name, .. }
        | ComponentRef::Dynamic { name, .. }
        | ComponentRef::Unknown { name, .. } => name,
        ComponentRef::Custom(custom) => &custom.name,
        _ => "",
    }
}

/// Whether `map` has an entry keyed `name`.
pub(crate) fn has<C: ComponentSet>(map: &ComponentMap<C>, name: &str) -> bool {
    map.iter().any(|entry| entry_name(&entry) == name)
}

/// Inserts a component a step synthesizes, and says so.
pub(crate) fn insert<C, T>(map: &mut ComponentMap<C>, component: T, cx: &mut UpgradeCx<'_>)
where
    C: ComponentSet + From<BiomeClientComponent>,
    T: Component<Set = BiomeClientComponent>,
{
    map.insert_typed(C::from(component.into_set()), true);
    note(
        cx,
        Code::from(&core_codes::SYNTHESIZED_COMPONENT),
        component_path(T::NAME),
    );
}

/// The component `T` of an older map, with whether a step inserted it.
pub(crate) fn find<T>(map: &ComponentMap<OlderComponent>) -> Option<(T, bool)>
where
    T: Component<Set = BiomeClientComponent> + Clone,
{
    map.iter().find_map(|entry| match entry {
        ComponentRef::Typed {
            value: OlderComponent::Newest(component),
            synthesized,
            ..
        } => T::from_set(component).map(|found| (found.clone(), synthesized)),
        _ => None,
    })
}

/// Writes back a component a step changed, in its place, and says so.
pub(crate) fn change<T>(
    map: &mut ComponentMap<OlderComponent>,
    component: T,
    synthesized: bool,
    cx: &mut UpgradeCx<'_>,
) where
    T: Component<Set = BiomeClientComponent>,
{
    map.insert_typed(OlderComponent::Newest(component.into_set()), synthesized);
    note(
        cx,
        Code::from(&core_codes::SYNTHESIZED_COMPONENT),
        component_path(T::NAME),
    );
}

/// The description's identifier path.
pub(crate) fn identifier_path() -> JsonPath {
    JsonPath::of_keys([PAYLOAD_KEY, "description", "identifier"])
}

/// An info finding about the document's identifier.
pub(crate) fn note_identifier(cx: &mut UpgradeCx<'_>, code: Code) {
    note(cx, code, identifier_path());
}

/// An info finding about the component `name`.
pub(crate) fn note_component(cx: &mut UpgradeCx<'_>, code: Code, name: &str) {
    note(cx, code, component_path(name));
}
