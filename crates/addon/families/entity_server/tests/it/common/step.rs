//! Running one step of the chain alone, over a document's text or a fixture pair of
//! `tests/fixtures/upgrade/` (`<name>.before.json` at the step's source version,
//! `<name>.after.json` at its target), and reading what it tells.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{ParseCx, Upgrade, UpgradeCx, VersionStruct};
use bedrock_addon_family_entity_server::codes as entity_codes;
use bedrock_addon_json::{JsonPath, JsonSlice, Value};

use super::{cx, fixture, json};

/// The code of a member an upgrade step drops.
pub const REMOVED_BY_UPGRADE: &str = "entity_server/member_removed_by_upgrade";

/// How a step runs.
#[derive(Clone, Copy, Default)]
pub struct Run {
    /// The document's original version; the struct's when `None`.
    pub original: Option<FormatVersion>,
    /// Section-A steps suppressed (the skip key is also read from the payload).
    pub skip_section_a: bool,
}

/// The payload of a whole document.
pub fn payload_of(document: &Value) -> Value {
    document
        .as_object()
        .and_then(|o| o.get("minecraft:entity"))
        .cloned()
        .expect("a minecraft:entity payload")
}

/// Runs `S`'s step over the document `before` (its text); the next struct's payload and the
/// step's findings.
pub fn run_text<S>(before: &str, run: Run, cx: &LoadContext) -> (Value, Diagnostics)
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    let document = json(before);
    let payload = payload_of(&document);
    let text = bedrock_addon_json::to_text(&payload).unwrap();
    let original = run.original.unwrap_or(S::VERSION);
    let mut at = JsonPath::new();
    at.push("minecraft:entity");
    let parse = ParseCx {
        load: cx,
        written: FormatVersionInput {
            version: Some(original),
            beta_literal: false,
            prerelease: false,
        },
        original_version: original,
        at,
    };
    let mut diagnostics = Diagnostics::default();
    let value = S::parse(JsonSlice::new(&text), &parse, &mut diagnostics)
        .unwrap_or_else(|| panic!("the source struct parses: {diagnostics:#?}"));
    let description = payload.as_object().and_then(|p| p.get("description"));
    let member = |key: &str| {
        description
            .and_then(|d| d.as_object())
            .and_then(|d| d.get(key))
            .and_then(Value::as_str)
            .map(std::borrow::ToOwned::to_owned)
    };
    let identifier = member("identifier").unwrap_or_default();
    let runtime = member("runtime_identifier");
    let skip = run.skip_section_a
        || payload
            .as_object()
            .is_some_and(|p| p.get("do_not_upgrade").is_some());
    let mut upgrade = UpgradeCx {
        load: cx,
        original_version: original,
        identifier: &identifier,
        actor_type: ActorType::for_entity(&identifier, runtime.as_deref()),
        skip_section_a: skip,
        reading: cx.reading,
        diagnostics: &mut diagnostics,
    };
    let next = value.upgrade(&mut upgrade);
    // As a load does when its chain is done: what the step moved is named as the file has
    // it.
    diagnostics.name_as_the_file_has_it();
    (next.write().expect("the next struct writes"), diagnostics)
}

/// Runs `S`'s step over the fixture `<name>.before.json` and compares the result with
/// `<name>.after.json`; returns the step's findings.
pub fn step<S>(name: &str, run: Run) -> Diagnostics
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    let before = fixture(&format!("upgrade/{name}.before.json"));
    let after = payload_of(&json(&fixture(&format!("upgrade/{name}.after.json"))));
    let (out, diagnostics) = run_text::<S>(&before, run, &cx());
    assert_eq!(
        out,
        after,
        "{name}: the step's output\n{}\ndiffers from the fixture",
        bedrock_addon_json::to_text(&out).unwrap()
    );
    diagnostics
}

/// Each finding as `<path below the payload key> | <text>`: the removal texts of
/// ("`%s` was removed by the %s upgrade", ours).
pub fn texts(found: &Diagnostics) -> Vec<String> {
    found
        .iter()
        .map(|d| {
            let path = d.location.json_path.to_string();
            let path = path
                .strip_prefix("minecraft:entity/")
                .unwrap_or(&path)
                .to_owned();
            format!(
                "{path} | {}",
                d.to_string().rsplit(" | ").next().unwrap_or_default()
            )
        })
        .collect()
}

/// The names of the codes at warning or above, in order.
pub fn warned(diagnostics: &Diagnostics) -> Vec<&'static str> {
    super::codes(diagnostics, Severity::Warning)
}

/// The names of the codes of the removals the steps tell with the crate's text
/// (`RemovedByUpgrade`), in order: informations, none above.
pub fn removed(diagnostics: &Diagnostics) -> Vec<&'static str> {
    let names: Vec<&'static str> = diagnostics
        .iter()
        .filter(|d| {
            d.is(&entity_codes::MEMBER_REMOVED_BY_UPGRADE)
                || d.is(&entity_codes::COMPONENT_REMOVED_BY_UPGRADE)
        })
        .inspect(|d| assert_eq!(d.severity, Severity::Info, "{d:?}"))
        .map(|d| d.code.id())
        .collect();
    names
}

/// Runs `S`'s step over each fixture and requires no finding.
pub fn quiet<S>(names: &[&str])
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    for name in names {
        let found = step::<S>(name, Run::default());
        assert!(found.is_empty(), "{name}: {found:#?}");
    }
}
