//! What the tests of the shared shapes check a refusal by: the reader's own error, its kind and
//! the member it names.

use bedrock_addon_core::schema::FromJson;
use bedrock_addon_core::shared::{ShapeError, ShapeErrorKind};
use bedrock_addon_json::Value;
use bedrock_addon_test_support::value::read;

/// A test of a refusal's kind.
pub(super) type KindIs = fn(&ShapeErrorKind) -> bool;

/// Requires the typed reader to refuse `json`, and the shape's own reader to refuse it at
/// `path` (its segments joined by `/`, empty for the root) with a kind `kind` accepts.
pub(super) fn assert_refused<T>(json: &str, path: &str, kind: KindIs)
where
    T: FromJson + TryFrom<Value, Error = ShapeError> + std::fmt::Debug,
{
    assert!(read::<T>(json).is_none(), "{json} must be refused");
    let value = bedrock_addon_json::from_str_jsonc(json).unwrap();
    let error = T::try_from(value).expect_err("must be refused");
    assert_eq!(error.path.to_string(), path, "where {json} is refused");
    assert!(kind(&error.kind), "{json} is refused as {:?}", error.kind);
}
