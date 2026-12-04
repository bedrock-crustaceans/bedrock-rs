//! Helpers the shape modules share: a family's members read from a fixture, the one finding of a
//! block descriptor, the `tags` of a tag descriptor and the paths findings are located at.

use bedrock_addon_core::diagnostic::{Diagnostics, Kind, Severity, codes};
use bedrock_addon_core::molang::SourceForm;
use bedrock_addon_core::schema::FromJson;
use bedrock_addon_json::{JsonPath, ToJson, Value};
use bedrock_addon_shared_shapes::BlockDescriptor;
use bedrock_addon_test_support::value::{compact, normalised, read};

/// Reads a fixture the way a family reads its file, and requires the written value to equal the
/// fixture.
pub fn read_fixture<T: FromJson + ToJson>(text: &str) -> T {
    let value: T = read(text).expect("the fixture reads");
    assert_eq!(compact(&value), normalised(text), "written form differs");
    value
}

/// The vanilla text of the single `InvalidValue` finding of `descriptor`, as it renders.
pub fn block_text(descriptor: &BlockDescriptor) -> String {
    let found = descriptor.check(&JsonPath::new(), Severity::Warning);
    assert_eq!(found.len(), 1);
    let code = &found.iter().next().unwrap().code;
    assert_eq!(code.kind(), Kind::InvalidValue, "{code:?}");
    code.vanilla().expect("a vanilla text")
}

/// The `tags` text of a `Tags` descriptor, which holds a plain string without a Molang version
/// of its own.
pub fn block_tags(descriptor: &BlockDescriptor) -> &str {
    match descriptor {
        BlockDescriptor::Tags { tags, .. } => {
            assert!(matches!(
                tags.form(),
                SourceForm::String {
                    context_version: None
                }
            ));
            tags.as_str()
        }
        other => panic!("not tags: {other:?}"),
    }
}

/// A JSON path from its segments: a number is an index, anything else a key.
pub fn path(segments: &[&str]) -> JsonPath {
    let mut path = JsonPath::new();
    for segment in segments {
        match segment.parse::<usize>() {
            Ok(index) => path.push_index(index),
            Err(_) => path.push(segment),
        }
    }
    path
}

/// The JSON text as a `Value`.
pub fn value(json: &str) -> Value {
    bedrock_addon_json::from_str_jsonc(json).expect("JSON")
}

/// The paths of the `UnrecognizedField` findings among `found`, each at `severity`.
pub fn unrecognized_at(found: &Diagnostics, severity: Severity) -> Vec<JsonPath> {
    found
        .iter()
        .filter(|d| d.is(&codes::UNRECOGNIZED_FIELD))
        .inspect(|d| assert_eq!(d.severity, severity))
        .map(|d| d.location.json_path.clone())
        .collect()
}

/// The paths of the `UnrecognizedField` warnings among `found` (a type the game reads with
/// cereal: code `0x4`, level 2 under the unstrict mask).
pub fn unrecognized(found: &Diagnostics) -> Vec<JsonPath> {
    unrecognized_at(found, Severity::Warning)
}
