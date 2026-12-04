//! The POI group of one pack: the files the loader reads, the types and tags they define, the
//! edges between tags and the findings of the cross-document rules.

use bedrock_addon_core::diagnostic::{Diagnostic, DiagnosticDetail};
use bedrock_addon_core::id::{BlockId, Id, Kind, PoiTagId, PoiTypeId};

mod cycles;
mod directories;
mod tags;
mod types;
mod vanilla;

/// A type identifier.
fn ty(text: &str) -> PoiTypeId {
    PoiTypeId::parse(text)
}

/// A tag identifier.
fn tg(text: &str) -> PoiTagId {
    PoiTagId::parse(text)
}

/// A block identifier.
fn bl(text: &str) -> BlockId {
    BlockId::parse(text)
}

/// The identifiers of `ids`, sorted.
fn sorted<K: Kind>(ids: &[Id<K>]) -> Vec<&str> {
    let mut out: Vec<&str> = ids.iter().map(Id::as_str).collect();
    out.sort_unstable();
    out
}

/// The name a finding's reference detail carries.
fn referenced(finding: &Diagnostic) -> Option<(&'static str, &str)> {
    match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference { kind, id, .. }) => Some((kind, id.as_str())),
        _ => None,
    }
}
