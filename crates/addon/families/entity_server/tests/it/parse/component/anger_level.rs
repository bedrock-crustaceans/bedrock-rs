//! `anger_level`: its sounds and refused input.

use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::AngerLevel;

use bedrock_addon_core::diagnostic::Severity;

use crate::common::component::*;

#[test]
fn anger_level_reads_its_sounds() {
    let (anger, d) = strict::<AngerLevel>(ANGER_LEVEL);
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(anger.on_increase_sounds.len(), 1);
    assert_eq!(anger.on_increase_sounds[0].sound, "listening");
}

#[test]
fn a_negative_annoyingness_is_refused() {
    let (value, d) = read_as::<AngerLevel>(r#"{"default_annoyingness": -1}"#, ConvertMode::Strict);
    assert!(value.is_none(), "{d:?}");
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_value",
            Severity::Error,
            "default_annoyingness"
        ),
        "{d:?}"
    );
}
