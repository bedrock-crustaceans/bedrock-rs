//! The engine's own spawn-group inputs of 1.26.60 (`tests/fixtures/engine/`). The library the
//! inputs come from is stripped; the candidate suite is `SpawnGroupDataLoaderUnitTests`.
//! `case-2.fmt.txt` is a format-string template the test fills before parsing.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_family_spawn_groups::SpawnGroup;

use super::common::{context, fixture, load_group, round_trip};

/// An engine input by file name.
fn engine(name: &str) -> String {
    fixture(&format!("engine/{name}"))
}

/// A `.fmt.txt` template with its `{}` filled in order.
fn render(name: &str, values: &[&str]) -> String {
    let mut text = engine(name);
    for value in values {
        text = text.replacen("{}", value, 1);
    }
    text.replace("{{", "{").replace("}}", "}")
}

/// The findings at warning level or above: `(code name, severity, path, text)`.
fn found(d: &Diagnostics) -> Vec<(String, Severity, String, String)> {
    d.iter()
        .filter(|f| f.severity >= Severity::Warning)
        .map(|f| {
            let name = f.code.id().to_owned();
            (
                name,
                f.severity,
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect()
}

/// The spawn groups: the template (`{}`: identifier, population control, one condition) loads
/// and round-trips; the empty payload is refused for its identifier, closed with "Failed to
/// load spawn groups".
#[test]
fn the_engine_s_spawn_groups() {
    let template = render(
        "case-2.fmt.txt",
        &[
            "test:group",
            "monster",
            r#""minecraft:weight": {"default": 1}"#,
        ],
    );
    let group = load_group(&template).unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
    assert!(
        found(group.diagnostics()).is_empty(),
        "{:#?}",
        group.diagnostics()
    );
    round_trip::<SpawnGroup>(group.value(), "definitions/spawn_groups/x.json", &context());
    let refused = load_group(&engine("case-3.json")).expect_err("refused");
    assert_eq!(
        found(&refused.diagnostics),
        [
            (
                "spawn/missing_identifier".to_owned(),
                Severity::Error,
                "minecraft:spawn_groups/description/identifier".to_owned(),
                "Missing identifier in spawn rule file".to_owned()
            ),
            (
                "spawn_groups/failed_groups".to_owned(),
                Severity::Error,
                String::new(),
                "Failed to load spawn groups".to_owned()
            ),
        ]
    );
}
