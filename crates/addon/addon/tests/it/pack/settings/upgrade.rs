//! The `v1_21_100 → v1_26_40` step of the pack-settings chain, on the vanilla example and through
//! `step_output`.

use bedrock_addon::json::Value;
use bedrock_addon::pack::settings::history::v1_21_100;
use bedrock_addon::pack::settings::{SavedSettings, SettingValue, Settings};
use bedrock_addon::version::FormatVersion;
use bedrock_addon::versioning::testing::{Checks, Run, step_output};
use indexmap::IndexMap;

use crate::pack::settings::common::{PACK, loads};

const V1_21_100: FormatVersion = FormatVersion::new(1, 21, 100);
const V1_26_40: FormatVersion = FormatVersion::new(1, 26, 40);

/// Two entries: one with `last_used` and every kind of value, one without either.
const TWO_ENTRIES: &str = r#"{"settings": [
    {"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "last_used": 5120331,
     "values": {"banana:slider": 2.5, "banana:toggle": true, "banana:dropdown": "apple"}},
    {"pack_id": "8f4e6e3c-5b2a-4c1d-9e7f-0a1b2c3d4e5f", "values": {}}
]}"#;

/// The two upgrade fixture pairs: `<name>.before.json` at 1.21.100 and `<name>.after.json`, the
/// same values at 1.26.40.
const PAIRS: [&str; 2] = ["v1_21_100_upgrade", "v1_21_100_no_last_used"];

/// The `before` file of the pair `name`, upgraded.
fn upgrade_pair(name: &str) -> SavedSettings {
    loads(&format!("{name}.before.json")).into_value()
}

#[test]
fn a_1_21_100_file_is_parsed_as_1_21_100_and_upgraded() {
    for name in PAIRS {
        let before = loads(&format!("{name}.before.json"));
        assert_eq!(before.version().parsed_as, V1_21_100, "{name}");
        assert!(before.version().upgraded, "{name}: the step ran");
    }
}

#[test]
fn a_1_26_40_file_is_parsed_as_1_26_40_and_not_upgraded() {
    for name in PAIRS {
        let after = loads(&format!("{name}.after.json"));
        assert_eq!(after.version().parsed_as, V1_26_40, "{name}");
        assert!(!after.version().upgraded, "{name}");
    }
}

#[test]
fn an_upgraded_1_21_100_file_equals_its_1_26_40_twin() {
    for name in PAIRS {
        let before = loads(&format!("{name}.before.json"));
        let after = loads(&format!("{name}.after.json"));
        assert_eq!(before.value(), after.value(), "{name}");
    }
}

#[test]
fn both_files_of_each_upgrade_pair_load_without_a_finding() {
    for name in PAIRS {
        for file in [format!("{name}.before.json"), format!("{name}.after.json")] {
            let document = loads(&file);
            assert!(
                document.diagnostics().is_empty(),
                "{file}: {:#?}",
                document.diagnostics()
            );
        }
    }
}

#[test]
fn the_upgraded_example_keeps_every_value_and_last_used() {
    let settings = upgrade_pair(PAIRS[0]);
    let values: IndexMap<String, SettingValue> = [
        ("banana:slider", SettingValue::Float(5.5)),
        ("banana:toggle", SettingValue::Bool(false)),
        ("banana:dropdown", SettingValue::String("apple".to_owned())),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect();
    let mut entry = Settings::new(PACK, values);
    entry.last_used = Some(5_120_331);
    assert_eq!(
        settings,
        SavedSettings {
            settings: vec![entry]
        }
    );
}

#[test]
fn an_absent_last_used_stays_absent_after_the_upgrade() {
    let settings = upgrade_pair(PAIRS[1]);
    assert_eq!(settings.settings.len(), 1);
    assert_eq!(settings.settings[0].last_used, None);
    assert_eq!(
        settings.settings[0].values["banana:toggle"],
        SettingValue::Bool(false)
    );
}

/// The member `key` of every element of `settings` in `payload`.
fn members(payload: &Value, key: &str) -> Vec<Option<Value>> {
    payload
        .as_object()
        .and_then(|o| o.get("settings"))
        .and_then(Value::as_array)
        .map_or_default(|entries| {
            entries
                .iter()
                .map(|entry| entry.as_object().and_then(|o| o.get(key)).cloned())
                .collect()
        })
}

/// The `v1_21_100 → v1_26_40` step moves every member of every element unchanged: each element
/// keeps each member (an absent `last_used` stays absent), and the names keep their order.
#[test]
fn the_v1_21_100_step_keeps_every_member_of_every_element() {
    let input = bedrock_addon::json::from_str_jsonc(TWO_ENTRIES).expect("the input");
    let checks = Checks::default();
    let output = step_output::<v1_21_100::SavedSettings>(&input, Run::default(), &checks)
        .expect("the step runs");
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    for key in ["pack_id", "last_used", "values"] {
        let before = members(&input, key);
        assert_eq!(before.len(), 2, "{key}");
        assert_eq!(members(&output.payload, key), before, "{key}");
    }
    let names: Vec<String> = members(&output.payload, "values")[0]
        .as_ref()
        .and_then(Value::as_object)
        .map_or_default(|o| o.iter().map(|(k, _)| k.as_str().to_owned()).collect());
    assert_eq!(names, ["banana:slider", "banana:toggle", "banana:dropdown"]);
}
