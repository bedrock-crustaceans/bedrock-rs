//! What a load tells of a small document, as lines `<code> <severity> <path below the
//! payload>`, and the checks on those lines.

use bedrock_addon_core::document::Content;

use super::{cx, doc, stable};

/// Every finding of the entity `identifier` with the payload members `rest` at `version`, as
/// `<code> <severity> <path below the payload>`, and the written entity on one line.
#[track_caller]
pub fn told(version: &str, identifier: &str, rest: &str) -> (Vec<String>, String) {
    let text = doc(
        version,
        &format!(r#"{{"description": {{"identifier": "{identifier}"}}, {rest}}}"#),
    );
    let (entity, found) = stable(&text, &cx());
    let said = found
        .iter()
        .map(|f| {
            let path = f.location.json_path.to_string();
            let path = path.strip_prefix("minecraft:entity/").unwrap_or(&path);
            format!("{} {:?} {path}", f.code.id(), f.severity)
        })
        .collect();
    let written = entity.to_json().expect("the entity writes");
    (
        said,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

#[track_caller]
pub fn has(found: &[String], finding: &str) {
    assert!(
        found.iter().any(|f| f == finding),
        "no `{finding}` in {found:#?}"
    );
}

/// The ids of the definitions of the dropped kind that the entity and the core declare.
pub const DROPPED: [&str; 9] = [
    "core/dropped_field",
    "core/dropped_field_worded",
    "core/dropped_component",
    "core/dropped_component_worded",
    "entity_server/actor_properties_not_loaded",
    "entity_server/member_removed_by_upgrade",
    "entity_server/component_removed_by_upgrade",
    "entity_server/damage_sensor_not_added",
    "entity_server/null_group_removed",
];

/// Requires no finding of the dropped kind told as `<severity> <path>`.
#[track_caller]
pub fn has_not_dropped(found: &[String], told: &str) {
    for id in DROPPED {
        has_not(found, &format!("{id} {told}"));
    }
}

/// Requires no finding of the dropped kind anywhere.
#[track_caller]
pub fn has_none_dropped(found: &[String]) {
    assert!(
        !found
            .iter()
            .any(|f| DROPPED.iter().any(|id| f.starts_with(&format!("{id} ")))),
        "{found:#?}"
    );
}

#[track_caller]
pub fn has_not(found: &[String], finding: &str) {
    assert!(
        !found.iter().any(|f| f == finding),
        "`{finding}` in {found:#?}"
    );
}

/// The written entity of `told` loads again without an error and is written as the same
/// text.
#[track_caller]
pub fn rereads(written: &str) {
    let (again, found) = stable(written, &cx());
    assert!(
        !found
            .iter()
            .any(|f| f.severity == bedrock_addon_core::diagnostic::Severity::Error),
        "{found:#?}"
    );
    let rewritten = again.to_json().expect("the entity writes");
    assert_eq!(
        rewritten.split_whitespace().collect::<Vec<_>>().join(" "),
        written
    );
}
