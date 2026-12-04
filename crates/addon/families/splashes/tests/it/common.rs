//! Helpers of the splashes tests.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_splashes::{SplashClient, Splashes};

/// `text` read as `splashes.json`; panics when the file is refused.
pub fn parse(text: &str) -> Document<Splashes> {
    Splashes::parse(
        &PackPath::from_static("splashes.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("a splashes file")
}

/// Findings as `(code name, severity)`, in order.
pub fn codes<'a>(
    diagnostics: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, Severity)> {
    diagnostics
        .into_iter()
        .map(|d| (d.code.id(), d.severity))
        .collect()
}

/// Findings as `(code name, severity, JSON path)`, in order.
pub fn located<'a>(
    diagnostics: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, Severity, String)> {
    diagnostics
        .into_iter()
        .map(|d| (d.code.id(), d.severity, d.location.json_path.to_string()))
        .collect()
}

/// The pool `doc` adds to an empty pool for `client`.
pub fn pool_of(doc: &Document<Splashes>, client: &SplashClient) -> Vec<String> {
    let mut pool = Vec::new();
    doc.apply(&mut pool, client);
    pool
}

/// A client of one list: `member` (`platforms`, `stores` or `treatments`) holds `"p"`.
pub fn client_with(member: &str) -> SplashClient {
    let one = vec!["p".to_owned()];
    match member {
        "platforms" => SplashClient {
            platforms: one,
            ..SplashClient::default()
        },
        "stores" => SplashClient {
            stores: one,
            ..SplashClient::default()
        },
        "treatments" => SplashClient {
            treatments: one,
            ..SplashClient::default()
        },
        other => panic!("no requirement category {other}"),
    }
}
